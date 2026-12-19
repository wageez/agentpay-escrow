#![no_std]
//! AgentPay Escrow — escrow pembayaran task untuk AI agent di Stellar Soroban.
//!
//! Payer mengunci token untuk sebuah task (hanya hash task yang on-chain);
//! agent submit hash deliverable; payer me-release dana, atau dana refund
//! setelah deadline bila tidak ada delivery, atau agent claim bila payer
//! diam melewati review window setelah delivery. Admin tidak bisa
//! memindahkan dana escrow. Sesuai scope `docs/PRODUCT.md` §5.

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address,
    BytesN,
    Env,
};

/// Jendela review payer setelah delivery sebelum agent boleh claim sendiri.
/// Demo: 1 jam. Produksi seharusnya hitungan hari.
pub const REVIEW_WINDOW: u64 = 3600;

// TTL storage: perpanjang jauh sebelum kedaluwarsa (~5 detik/ledger,
// 500_000 ledger ≈ 29 hari).
const TTL_THRESHOLD: u32 = 100_000;
const TTL_EXTEND_TO: u32 = 500_000;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    InvalidAmount = 3,
    InvalidDeadline = 4,
    SameParty = 5,
    EscrowNotFound = 6,
    InvalidStatus = 7,
    DeadlinePassed = 8,
    DeadlineNotReached = 9,
    ReviewWindowNotPassed = 10,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Status {
    Funded = 0,
    Delivered = 1,
    Released = 2,
    Refunded = 3,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Escrow {
    pub payer: Address,
    pub agent: Address,
    pub amount: i128,
    /// Unix timestamp (detik). Delivery diterima s.d. waktu ini; refund
    /// dibuka setelah waktu ini bila belum ada delivery.
    pub deadline: u64,
    /// Hash 32-byte deskripsi task (mis. SHA-256 dari JSON task).
    pub task_hash: BytesN<32>,
    /// Hash 32-byte deliverable; None sebelum `submit_delivery`.
    pub deliverable_hash: Option<BytesN<32>>,
    /// Unix timestamp delivery; 0 sebelum `submit_delivery`.
    pub delivered_at: u64,
    pub status: Status,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Token,
    NextId,
    Escrow(u64),
}


#[contractevent]
pub struct Init {
    #[topic]
    pub admin: Address,
    pub token: Address,
}

#[contractevent]
pub struct Created {
    #[topic]
    pub escrow_id: u64,
    pub payer: Address,
    pub agent: Address,
    pub amount: i128,
    pub deadline: u64,
}

#[contractevent]
pub struct Delivered {
    #[topic]
    pub escrow_id: u64,
    pub agent: Address,
    pub deliverable_hash: BytesN<32>,
}

#[contractevent]
pub struct Released {
    #[topic]
    pub escrow_id: u64,
    pub payer: Address,
    pub agent: Address,
    pub amount: i128,
}

#[contractevent]
pub struct Refunded {
    #[topic]
    pub escrow_id: u64,
    pub payer: Address,
    pub amount: i128,
}

#[contract]
pub struct AgentPayEscrow;

#[contractimpl]
impl AgentPayEscrow {
    /// Inisialisasi sekali saja. Admin hanya tercatat; ia tidak punya kuasa
    /// atas dana escrow.
    pub fn initialize(env: Env, admin: Address, token: Address) -> Result<(), Error> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(Error::AlreadyInitialized);
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::NextId, &1u64);
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
        Init { admin, token }.publish(&env);
        Ok(())
    }

    /// Buat escrow dan tarik `amount` token dari payer ke kontrak.
    /// Mengembalikan escrow_id (mulai dari 1, naik terus).
    pub fn create_escrow(
        env: Env,
        payer: Address,
        agent: Address,
        amount: i128,
        deadline: u64,
        task_hash: BytesN<32>,
    ) -> Result<u64, Error> {
        payer.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if deadline <= env.ledger().timestamp() {
            return Err(Error::InvalidDeadline);
        }
        if payer == agent {
            return Err(Error::SameParty);
        }
        let token_addr = Self::token(env.clone())?;
        token::Client::new(&env, &token_addr).transfer(
            &payer,
            &env.current_contract_address(),
            &amount,
        );

        let id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextId)
            .unwrap_or(1);
        let escrow = Escrow {
            payer: payer.clone(),
            agent: agent.clone(),
            amount,
            deadline,
            task_hash,
            deliverable_hash: None,
            delivered_at: 0,
            status: Status::Funded,
        };
        Self::save(&env, id, &escrow);
        env.storage().instance().set(&DataKey::NextId, &(id + 1));
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
        Created {
            escrow_id: id,
            payer,
            agent,
            amount,
            deadline,
        }
        .publish(&env);
        Ok(id)
    }

    /// Agent mencatat hash deliverable. Hanya status Funded dan
    /// `now <= deadline`.
    pub fn submit_delivery(
        env: Env,
        escrow_id: u64,
        deliverable_hash: BytesN<32>,
    ) -> Result<(), Error> {
        let mut escrow = Self::get_escrow(env.clone(), escrow_id)?;
        escrow.agent.require_auth();
        if escrow.status != Status::Funded {
            return Err(Error::InvalidStatus);
        }
        let now = env.ledger().timestamp();
        if now > escrow.deadline {
            return Err(Error::DeadlinePassed);
        }
        escrow.deliverable_hash = Some(deliverable_hash.clone());
        escrow.delivered_at = now;
        escrow.status = Status::Delivered;
        Self::save(&env, escrow_id, &escrow);
        Delivered {
            escrow_id,
            agent: escrow.agent.clone(),
            deliverable_hash,
        }
        .publish(&env);
        Ok(())
    }

    /// Payer me-release dana ke agent (status Funded atau Delivered).
    pub fn release(env: Env, escrow_id: u64) -> Result<(), Error> {
        let mut escrow = Self::get_escrow(env.clone(), escrow_id)?;
        escrow.payer.require_auth();
        if escrow.status != Status::Funded && escrow.status != Status::Delivered {
            return Err(Error::InvalidStatus);
        }
        escrow.status = Status::Released;
        Self::save(&env, escrow_id, &escrow);
        Self::pay(&env, &escrow.agent, escrow.amount)?;
        Released {
            escrow_id,
            payer: escrow.payer.clone(),
            agent: escrow.agent.clone(),
            amount: escrow.amount,
        }
        .publish(&env);
        Ok(())
    }

    /// Payer refund dana. Hanya status Funded dan `now > deadline`
    /// (tidak ada delivery tepat waktu).
    pub fn refund(env: Env, escrow_id: u64) -> Result<(), Error> {
        let mut escrow = Self::get_escrow(env.clone(), escrow_id)?;
        escrow.payer.require_auth();
        if escrow.status != Status::Funded {
            return Err(Error::InvalidStatus);
        }
        if env.ledger().timestamp() <= escrow.deadline {
            return Err(Error::DeadlineNotReached);
        }
        escrow.status = Status::Refunded;
        Self::save(&env, escrow_id, &escrow);
        Self::pay(&env, &escrow.payer, escrow.amount)?;
        Refunded {
            escrow_id,
            payer: escrow.payer.clone(),
            amount: escrow.amount,
        }
        .publish(&env);
        Ok(())
    }

    /// Agent claim dana bila payer diam melewati review window setelah
    /// delivery (`now > delivered_at + REVIEW_WINDOW`).
    pub fn claim(env: Env, escrow_id: u64) -> Result<(), Error> {
        let mut escrow = Self::get_escrow(env.clone(), escrow_id)?;
        escrow.agent.require_auth();
        if escrow.status != Status::Delivered {
            return Err(Error::InvalidStatus);
        }
        if env.ledger().timestamp() <= escrow.delivered_at + REVIEW_WINDOW {
            return Err(Error::ReviewWindowNotPassed);
        }
        escrow.status = Status::Released;
        Self::save(&env, escrow_id, &escrow);
        Self::pay(&env, &escrow.agent, escrow.amount)?;
        Released {
            escrow_id,
            payer: escrow.payer.clone(),
            agent: escrow.agent.clone(),
            amount: escrow.amount,
        }
        .publish(&env);
        Ok(())
    }

    pub fn get_escrow(env: Env, escrow_id: u64) -> Result<Escrow, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Escrow(escrow_id))
            .ok_or(Error::EscrowNotFound)
    }

    /// Jumlah escrow yang pernah dibuat (id terakhir).
    pub fn escrow_count(env: Env) -> u64 {
        let next: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextId)
            .unwrap_or(1);
        next.saturating_sub(1)
    }

    pub fn admin(env: Env) -> Result<Address, Error> {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(Error::NotInitialized)
    }

    pub fn token(env: Env) -> Result<Address, Error> {
        env.storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(Error::NotInitialized)
    }
}

impl AgentPayEscrow {
    fn save(env: &Env, id: u64, escrow: &Escrow) {
        let key = DataKey::Escrow(id);
        env.storage().persistent().set(&key, escrow);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
    }

    fn pay(env: &Env, to: &Address, amount: i128) -> Result<(), Error> {
        let token_addr = Self::token(env.clone())?;
        token::Client::new(env, &token_addr).transfer(
            &env.current_contract_address(),
            to,
            &amount,
        );
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, Ledger as _},
        token::{Client as TokenClient, StellarAssetClient},
    };

    struct Fixture {
        env: Env,
        client: AgentPayEscrowClient<'static>,
        token: TokenClient<'static>,
        admin: Address,
        payer: Address,
        agent: Address,
    }

    fn setup() -> Fixture {
        let env = Env::default();
        env.mock_all_auths();
        env.ledger().set_timestamp(1_700_000_000);
        let admin = Address::generate(&env);
        let payer = Address::generate(&env);
        let agent = Address::generate(&env);

        let token_contract = env.register_stellar_asset_contract_v2(admin.clone());
        let token_addr = token_contract.address();
        StellarAssetClient::new(&env, &token_addr).mint(&payer, &1_000_000);

        let contract_id = env.register(AgentPayEscrow, ());
        let client = AgentPayEscrowClient::new(&env, &contract_id);
        client.initialize(&admin, &token_addr);

        Fixture {
            token: TokenClient::new(&env, &token_addr),
            env,
            client,
            admin,
            payer,
            agent,
        }
    }

    fn hash(env: &Env, byte: u8) -> BytesN<32> {
        BytesN::from_array(env, &[byte; 32])
    }

    fn create(f: &Fixture, amount: i128, ttl: u64) -> u64 {
        let deadline = f.env.ledger().timestamp() + ttl;
        f.client
            .create_escrow(&f.payer, &f.agent, &amount, &deadline, &hash(&f.env, 7))
    }

    #[test]
    fn create_pulls_funds_delivery_then_release_pays_agent() {
        let f = setup();
        let id = create(&f, 250_000, 3600);
        assert_eq!(id, 1);
        assert_eq!(f.client.escrow_count(), 1);
        assert_eq!(f.token.balance(&f.payer), 750_000);
        assert_eq!(f.token.balance(&f.client.address), 250_000);
        assert_eq!(f.client.get_escrow(&id).status, Status::Funded);

        f.client.submit_delivery(&id, &hash(&f.env, 9));
        let escrow = f.client.get_escrow(&id);
        assert_eq!(escrow.status, Status::Delivered);
        assert_eq!(escrow.deliverable_hash, Some(hash(&f.env, 9)));

        f.client.release(&id);
        assert_eq!(f.token.balance(&f.agent), 250_000);
        assert_eq!(f.token.balance(&f.client.address), 0);
        assert_eq!(f.client.get_escrow(&id).status, Status::Released);

        // Double-settle ditolak.
        assert_eq!(
            f.client.try_release(&id),
            Err(Ok(Error::InvalidStatus))
        );
        assert_eq!(f.client.try_claim(&id), Err(Ok(Error::InvalidStatus)));
    }

    #[test]
    fn release_without_payer_auth_fails() {
        let f = setup();
        let id = create(&f, 100_000, 3600);
        // Tanpa auth siapa pun, require_auth payer harus gagal.
        f.env.set_auths(&[]);
        assert!(f.client.try_release(&id).is_err());
        assert_eq!(f.token.balance(&f.agent), 0);
    }

    #[test]
    fn refund_only_after_deadline_without_delivery() {
        let f = setup();
        let id = create(&f, 400_000, 3600);
        assert_eq!(
            f.client.try_refund(&id),
            Err(Ok(Error::DeadlineNotReached))
        );

        let deadline = f.client.get_escrow(&id).deadline;
        f.env.ledger().set_timestamp(deadline + 1);
        // Delivery terlambat ditolak.
        assert_eq!(
            f.client.try_submit_delivery(&id, &hash(&f.env, 9)),
            Err(Ok(Error::DeadlinePassed))
        );
        f.client.refund(&id);
        assert_eq!(f.token.balance(&f.payer), 1_000_000);
        assert_eq!(f.client.get_escrow(&id).status, Status::Refunded);
    }

    #[test]
    fn claim_only_after_review_window() {
        let f = setup();
        let id = create(&f, 300_000, 86_400);
        // Claim sebelum delivery ditolak.
        assert_eq!(f.client.try_claim(&id), Err(Ok(Error::InvalidStatus)));

        f.client.submit_delivery(&id, &hash(&f.env, 9));
        assert_eq!(
            f.client.try_claim(&id),
            Err(Ok(Error::ReviewWindowNotPassed))
        );
        // Refund tidak tersedia setelah delivery.
        assert_eq!(f.client.try_refund(&id), Err(Ok(Error::InvalidStatus)));

        let delivered_at = f.client.get_escrow(&id).delivered_at;
        f.env
            .ledger()
            .set_timestamp(delivered_at + REVIEW_WINDOW + 1);
        f.client.claim(&id);
        assert_eq!(f.token.balance(&f.agent), 300_000);
        assert_eq!(f.client.get_escrow(&id).status, Status::Released);
    }

    #[test]
    fn rejects_invalid_create_and_reinitialize() {
        let f = setup();
        let now = f.env.ledger().timestamp();
        assert_eq!(
            f.client
                .try_create_escrow(&f.payer, &f.agent, &0, &(now + 60), &hash(&f.env, 7)),
            Err(Ok(Error::InvalidAmount))
        );
        assert_eq!(
            f.client
                .try_create_escrow(&f.payer, &f.agent, &10, &now, &hash(&f.env, 7)),
            Err(Ok(Error::InvalidDeadline))
        );
        assert_eq!(
            f.client
                .try_create_escrow(&f.payer, &f.payer, &10, &(now + 60), &hash(&f.env, 7)),
            Err(Ok(Error::SameParty))
        );
        assert_eq!(
            f.client.try_initialize(&f.admin, &f.token.address),
            Err(Ok(Error::AlreadyInitialized))
        );
        assert_eq!(
            f.client.try_get_escrow(&99),
            Err(Ok(Error::EscrowNotFound))
        );
    }
}
