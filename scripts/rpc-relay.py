#!/usr/bin/env python3
"""Relay JSON-RPC lokal -> Stellar testnet RPC.

Untuk lingkungan proxy-only di mana stellar CLI tidak memakai env proxy:
jalankan relay ini, lalu arahkan CLI ke http://127.0.0.1:8799.

    python3 scripts/rpc-relay.py &
    stellar contract deploy --rpc-url http://127.0.0.1:8799 \
        --network-passphrase 'Test SDF Network ; September 2015' ...

Relay hanya meneruskan POST JSON-RPC ke RPC testnet resmi memakai
HTTPS_PROXY dari environment (urllib menghormatinya). Tanpa secret.
"""
import json
import subprocess
import os
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

UPSTREAM = os.environ.get("STELLAR_RPC_UPSTREAM", "https://soroban-testnet.stellar.org")
PORT = int(os.environ.get("RPC_RELAY_PORT", "8799"))


def forward(body: bytes):
    # curl menangani proxy + HTTP/2 upstream lebih andal daripada urllib
    # (respons simulateTransaction besar terpotong di urllib: IncompleteRead).
    last_err = None
    for attempt in range(4):
        proc = subprocess.run(
            ["curl", "-sS", "--max-time", "60", "-X", "POST", UPSTREAM,
             "-H", "Content-Type: application/json",
             "-H", "User-Agent: stellar-cli/30.1.0",
             "--data-binary", "@-", "-w", "\n%{http_code}"],
            input=body, capture_output=True, timeout=90,
        )
        if proc.returncode == 0 and proc.stdout:
            data, _, code = proc.stdout.rpartition(b"\n")
            return data, int(code or 200)
        last_err = RuntimeError(proc.stderr.decode(errors="replace")[:300])
        time.sleep(1 + attempt)
    raise last_err


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        try:
            data, status = forward(body)
            method = json.loads(body or b"{}").get("method", "?")
            print(f"{method} -> {status} ({len(body)}B)", flush=True)
        except Exception as e:
            print(f"relay error: {e!r}", flush=True)
            data = json.dumps(
                {"jsonrpc": "2.0", "id": None,
                 "error": {"code": -32000, "message": f"relay upstream error: {e}"}}
            ).encode()
            status = 502
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        pass


if __name__ == "__main__":
    print(f"relay http://127.0.0.1:{PORT} -> {UPSTREAM}", flush=True)
    ThreadingHTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
