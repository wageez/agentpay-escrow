"use strict";
/* AgentPay Escrow — frontend demo.
   Mode demo: state lokal di localStorage, TANPA wallet/dana asli.
   Sambungan testnet: isi contractId dll. di config.json (panel Bukti testnet).
   TODO integrasi kontrak (setelah deploy): ganti createEscrow/release/refund
   lokal di bawah dengan pemanggilan Soroban via rpcUrl + wallet (mis. Freighter),
   memakai contractId dari config.json. Bentuk data escrow dipertahankan sama. */

const STORAGE_KEY = "agentpay-escrows-v1";
const DEFAULT_CONFIG = {
  contractId: "", network: "Stellar Testnet",
  rpcUrl: "https://soroban-testnet.stellar.org",
  explorerUrl: "https://stellar.expert/explorer/testnet",
  deployTxHash: "", sampleTxHashes: []
};
let config = { ...DEFAULT_CONFIG };
let filter = "all";

const $ = (id) => document.getElementById(id);
const esc = (s) => String(s).replace(/[&<>"']/g,
  (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
const fmtXlm = (n) => Number(n).toLocaleString("id-ID", { maximumFractionDigits: 7 }) + " XLM";
const fmtDate = (iso) => new Date(iso).toLocaleString("id-ID",
  { dateStyle: "medium", timeStyle: "short" });
const short = (s, n = 10) => (s && s.length > n * 2 + 1) ? s.slice(0, n) + "…" + s.slice(-6) : (s || "—");

async function sha256Hex(text) {
  if (window.crypto && crypto.subtle) {
    const buf = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text));
    return [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, "0")).join("");
  }
  // Fallback non-kriptografis (hanya bila crypto.subtle tak tersedia, mis. konteks non-aman)
  let h = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) { h ^= text.charCodeAt(i); h = Math.imul(h, 0x01000193); }
  return "fnv1a-" + (h >>> 0).toString(16).padStart(8, "0");
}

function seedEscrows() {
  const now = Date.now();
  return [
    { id: "ESC-1001", agent: "GAGENTDEMOXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX1",
      amount: 25, deadline: new Date(now + 2 * 864e5).toISOString(),
      task: "Ringkas 10 artikel Stellar jadi laporan 1 halaman (PDF)",
      taskHash: "demo-seed-hash-1001", status: "Funded",
      createdAt: new Date(now - 36e5).toISOString(), settledAt: null, demoTx: "demo-create-1001" },
    { id: "ESC-1002", agent: "GAGENTDEMOXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX2",
      amount: 10, deadline: new Date(now - 864e5).toISOString(),
      task: "Terjemahkan landing page ke Bahasa Indonesia",
      taskHash: "demo-seed-hash-1002", status: "Released",
      createdAt: new Date(now - 3 * 864e5).toISOString(),
      settledAt: new Date(now - 2 * 864e5).toISOString(), demoTx: "demo-release-1002" }
  ];
}

function loadEscrows() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) return JSON.parse(raw);
  } catch (e) { /* localStorage tak tersedia: lanjut dengan seed di memori */ }
  const seed = seedEscrows();
  saveEscrows(seed);
  return seed;
}
function saveEscrows(list) {
  try { localStorage.setItem(STORAGE_KEY, JSON.stringify(list)); } catch (e) { /* abaikan */ }
}
let escrows = loadEscrows();

function renderStats() {
  const sum = (st) => escrows.filter((e) => e.status === st)
    .reduce((a, e) => a + Number(e.amount), 0);
  const active = escrows.filter((e) => e.status === "Funded").length;
  $("stats").innerHTML = [
    [active, "Escrow aktif"], [fmtXlm(sum("Funded")), "Terkunci (demo)"],
    [fmtXlm(sum("Released")), "Released"], [fmtXlm(sum("Refunded")), "Refunded"]
  ].map(([v, l]) => `<div class="stat"><b>${esc(v)}</b><span>${esc(l)}</span></div>`).join("");
}

function renderList() {
  const now = Date.now();
  const visible = escrows.filter((e) => filter === "all" || e.status === filter);
  $("emptyMsg").hidden = visible.length > 0;
  $("escrowList").innerHTML = visible.map((e) => {
    const expired = e.status === "Funded" && new Date(e.deadline).getTime() < now;
    const label = expired ? "Funded · deadline lewat" : e.status;
    const actions = e.status === "Funded" ? `
      <div class="actions">
        <button class="btn btn-release" data-action="release" data-id="${esc(e.id)}">✓ Release ke agent</button>
        <button class="btn btn-refund" data-action="refund" data-id="${esc(e.id)}">↩ Refund ke payer${expired ? " (deadline lewat)" : ""}</button>
      </div>` : `<p class="muted">Selesai ${e.settledAt ? fmtDate(e.settledAt) : ""} · demo tx <code>${esc(e.demoTx)}</code></p>`;
    return `<article class="escrow">
      <div class="escrow-head">
        <span class="amount">${esc(fmtXlm(e.amount))}</span>
        <span class="status status-${esc(e.status)}">${esc(label)}</span>
      </div>
      <dl>
        <dt>ID</dt><dd><code>${esc(e.id)}</code></dd>
        <dt>Agent</dt><dd><code title="${esc(e.agent)}">${esc(short(e.agent, 14))}</code></dd>
        <dt>Task</dt><dd>${esc(e.task)}</dd>
        <dt>Task hash</dt><dd><code title="${esc(e.taskHash)}">${esc(short(e.taskHash, 16))}</code></dd>
        <dt>Deadline</dt><dd>${esc(fmtDate(e.deadline))}${expired ? " ⚠️" : ""}</dd>
        <dt>Dibuat</dt><dd>${esc(fmtDate(e.createdAt))}</dd>
      </dl>${actions}</article>`;
  }).join("");
  renderStats();
}

function settle(id, status) {
  const e = escrows.find((x) => x.id === id);
  if (!e || e.status !== "Funded") return;
  e.status = status;
  e.settledAt = new Date().toISOString();
  e.demoTx = "demo-" + status.toLowerCase() + "-" + id.replace("ESC-", "");
  saveEscrows(escrows);
  renderList();
}

async function renderProof() {
  try {
    const res = await fetch("config.json", { cache: "no-store" });
    if (res.ok) config = { ...DEFAULT_CONFIG, ...(await res.json()) };
  } catch (e) { /* dibuka via file:// — pakai default, panel tetap tampil */ }
  const ex = (config.explorerUrl || "").replace(/\/$/, "");
  const txLink = (h) => ex && h
    ? `<a href="${esc(ex)}/tx/${esc(h)}" target="_blank" rel="noopener"><code>${esc(short(h, 14))}</code></a>`
    : `<code>${esc(h || "—")}</code>`;
  const connected = Boolean(config.contractId);
  const badge = $("modeBadge");
  badge.textContent = connected
    ? "Demo UI · kontrak testnet terhubung via config.json"
    : "Demo mode — testnet contract di config.json";
  badge.classList.toggle("badge-live", connected);
  const samples = Array.isArray(config.sampleTxHashes) ? config.sampleTxHashes.filter(Boolean) : [];
  $("proofPanel").innerHTML = `
    <dt>Status kontrak</dt><dd>${connected
      ? "✅ Terhubung (config.json)"
      : "⏳ Belum terhubung — contractId di config.json masih kosong"}</dd>
    <dt>Network</dt><dd>${esc(config.network || "—")}</dd>
    <dt>Contract ID</dt><dd>${connected
      ? (ex ? `<a href="${esc(ex)}/contract/${esc(config.contractId)}" target="_blank" rel="noopener"><code>${esc(config.contractId)}</code></a>`
            : `<code>${esc(config.contractId)}</code>`)
      : "— (belum terhubung)"}</dd>
    <dt>RPC URL</dt><dd><code>${esc(config.rpcUrl || "—")}</code></dd>
    <dt>Explorer</dt><dd>${ex ? `<a href="${esc(ex)}" target="_blank" rel="noopener">${esc(ex)}</a>` : "—"}</dd>
    <dt>Deploy tx</dt><dd>${config.deployTxHash ? txLink(config.deployTxHash) : "— (belum terhubung)"}</dd>
    <dt>Contoh tx</dt><dd>${samples.length ? samples.map(txLink).join("<br>") : "— (belum terhubung)"}</dd>`;
}

function initForm() {
  const dl = $("deadline");
  const d = new Date(Date.now() + 864e5);
  d.setMinutes(d.getMinutes() - d.getTimezoneOffset());
  dl.value = d.toISOString().slice(0, 16);

  $("task").addEventListener("input", async (ev) => {
    const v = ev.target.value.trim();
    $("hashPreview").textContent = v ? short(await sha256Hex(v), 20) : "—";
  });

  $("escrowForm").addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const agent = $("agent").value.trim();
    const amount = Number($("amount").value);
    const deadline = new Date($("deadline").value);
    const task = $("task").value.trim();
    const msg = $("formMsg");
    if (!/^G[A-Z2-7]{10,}$/i.test(agent) && agent.length < 8) {
      msg.textContent = "⚠️ Alamat agent tidak valid (harus alamat Stellar G…)."; return;
    }
    if (!(amount > 0)) { msg.textContent = "⚠️ Jumlah harus lebih dari 0."; return; }
    if (isNaN(deadline)) { msg.textContent = "⚠️ Deadline tidak valid."; return; }
    if (!task) { msg.textContent = "⚠️ Deskripsi task wajib diisi."; return; }
    const id = "ESC-" + (1000 + escrows.length + 1);
    escrows.unshift({
      id, agent, amount, deadline: deadline.toISOString(), task,
      taskHash: await sha256Hex(task), status: "Funded",
      createdAt: new Date().toISOString(), settledAt: null,
      demoTx: "demo-create-" + id.replace("ESC-", "")
    });
    saveEscrows(escrows);
    filter = "all";
    document.querySelectorAll(".chip").forEach((c) =>
      c.classList.toggle("active", c.dataset.filter === "all"));
    renderList();
    msg.textContent = `✅ Escrow ${id} dibuat (demo): ${fmtXlm(amount)} terkunci untuk agent.`;
    ev.target.reset(); initFormDefaultsOnly();
  });
}
function initFormDefaultsOnly() {
  const d = new Date(Date.now() + 864e5);
  d.setMinutes(d.getMinutes() - d.getTimezoneOffset());
  $("deadline").value = d.toISOString().slice(0, 16);
  $("hashPreview").textContent = "—";
}

document.querySelectorAll(".chip").forEach((chip) =>
  chip.addEventListener("click", () => {
    filter = chip.dataset.filter;
    document.querySelectorAll(".chip").forEach((c) => c.classList.toggle("active", c === chip));
    renderList();
  }));
$("escrowList").addEventListener("click", (ev) => {
  const btn = ev.target.closest("button[data-action]");
  if (!btn) return;
  settle(btn.dataset.id, btn.dataset.action === "release" ? "Released" : "Refunded");
});
$("resetBtn").addEventListener("click", () => {
  escrows = seedEscrows();
  saveEscrows(escrows);
  renderList();
});

initForm();
renderList();
renderProof();
