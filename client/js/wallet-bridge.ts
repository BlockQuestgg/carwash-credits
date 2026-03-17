/// Wallet bridge — connects to Phantom, Backpack, or Solflare via
/// @solana/wallet-adapter packages. Exposes `window.walletBridge`
/// consumed by the Leptos WASM layer.

import { type Adapter } from "@solana/wallet-adapter-base";
import { PhantomWalletAdapter } from "@solana/wallet-adapter-phantom";
import { SolflareWalletAdapter } from "@solana/wallet-adapter-solflare";
import { BackpackWalletAdapter } from "@solana/wallet-adapter-backpack";
import {
  Connection,
  PublicKey,
  Transaction,
  TransactionInstruction,
} from "@solana/web3.js";

/** Shape of a single instruction passed from Rust as JSON. */
interface InstructionJson {
  programId: string;
  accounts: { pubkey: string; isSigner: boolean; isWritable: boolean }[];
  data: string; // base64-encoded
}

interface WalletBridge {
  _connected: boolean;
  _address: string | null;
  _adapter: Adapter | null;
  getAvailableWallets(): string[];
  connect(walletName: string): Promise<string>;
  disconnect(): Promise<void>;
  getAddress(): string | null;
  isConnected(): boolean;
  signAndSendTransaction(instructionsJson: string): Promise<string>;
}

/** Detect which wallets are installed in the browser. */
function getAvailableWallets(): string[] {
  const wallets: string[] = [];
  if ((window as any).phantom?.solana) wallets.push("Phantom");
  if ((window as any).backpack) wallets.push("Backpack");
  if ((window as any).solflare) wallets.push("Solflare");
  return wallets;
}

/** Create the adapter for a given wallet name. */
function createAdapter(name: string): Adapter {
  switch (name) {
    case "Phantom":
      return new PhantomWalletAdapter();
    case "Backpack":
      return new BackpackWalletAdapter();
    case "Solflare":
      return new SolflareWalletAdapter();
    default:
      throw new Error(`Unknown wallet: ${name}`);
  }
}

/** Decode a base64 string to Uint8Array. */
function base64ToBytes(b64: string): Uint8Array {
  const bin = atob(b64);
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) {
    bytes[i] = bin.charCodeAt(i);
  }
  return bytes;
}

const RPC_URL = "http://localhost:8899";

const walletBridge: WalletBridge = {
  _connected: false,
  _address: null,
  _adapter: null,

  getAvailableWallets(): string[] {
    return getAvailableWallets();
  },

  async connect(walletName: string): Promise<string> {
    const adapter = createAdapter(walletName);
    await adapter.connect();

    const pubkey = adapter.publicKey;
    if (!pubkey) {
      throw new Error("Wallet connected but no public key returned.");
    }

    const address = pubkey.toBase58();
    this._adapter = adapter;
    this._connected = true;
    this._address = address;
    return address;
  },

  async disconnect(): Promise<void> {
    if (this._adapter) {
      await this._adapter.disconnect();
    }
    this._adapter = null;
    this._connected = false;
    this._address = null;
  },

  getAddress(): string | null {
    return this._address;
  },

  isConnected(): boolean {
    return this._connected;
  },

  async signAndSendTransaction(instructionsJson: string): Promise<string> {
    if (!this._adapter || !this._adapter.publicKey) {
      throw new Error("Wallet not connected");
    }

    const ixs: InstructionJson[] = JSON.parse(instructionsJson);
    const connection = new Connection(RPC_URL, "confirmed");

    // Build web3.js TransactionInstructions
    const txIxs = ixs.map((ix) => {
      return new TransactionInstruction({
        programId: new PublicKey(ix.programId),
        keys: ix.accounts.map((acc) => ({
          pubkey: new PublicKey(acc.pubkey),
          isSigner: acc.isSigner,
          isWritable: acc.isWritable,
        })),
        data: Buffer.from(base64ToBytes(ix.data)),
      });
    });

    const { blockhash } = await connection.getLatestBlockhash("confirmed");

    const tx = new Transaction();
    tx.recentBlockhash = blockhash;
    tx.feePayer = this._adapter.publicKey;
    txIxs.forEach((ix) => tx.add(ix));

    const signed = await this._adapter.signTransaction!(tx);
    const raw = signed.serialize();
    const sig = await connection.sendRawTransaction(raw, {
      skipPreflight: false,
      preflightCommitment: "confirmed",
    });

    return sig;
  },
};

(window as unknown as { walletBridge: WalletBridge }).walletBridge =
  walletBridge;
