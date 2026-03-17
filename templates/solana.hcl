version = 1
provider = "solana"

command "get_balance" {
  title       = "Get SOL Balance"
  summary     = "Check SOL balance for a wallet address"
  description = "Returns the SOL balance in lamports for the given public key."

  categories = ["solana"]

  annotations {
    mode = "read"
  }

  param "address" {
    type        = "string"
    required    = true
    description = "Base58-encoded public key"
  }

  param "rpc_url" {
    type        = "string"
    required    = false
    default     = "http://localhost:8899"
    description = "Solana RPC endpoint URL"
  }

  operation {
    protocol = "http"
    method   = "POST"
    url      = "{{ args.rpc_url }}"
    headers  = { "Content-Type" = "application/json" }

    body {
      kind = "json"
      value = {
        jsonrpc = "2.0"
        id      = 1
        method  = "getBalance"
        params  = ["{{ args.address }}"]
      }
    }
  }

  result {
    decode = "json"
    output = "{{ result }}"
  }
}

command "get_account_info" {
  title       = "Get Account Info"
  summary     = "Fetch account data for a public key"
  description = "Returns account info including lamports, owner, data, and executable flag. Data is base64-encoded."
  categories  = ["solana"]

  annotations {
    mode = "read"
  }

  param "address" {
    type        = "string"
    required    = true
    description = "Base58-encoded public key"
  }

  param "rpc_url" {
    type        = "string"
    required    = false
    default     = "http://localhost:8899"
    description = "Solana RPC endpoint URL"
  }

  operation {
    protocol = "http"
    method   = "POST"
    url      = "{{ args.rpc_url }}"
    headers  = { "Content-Type" = "application/json" }

    body {
      kind = "json"
      value = {
        jsonrpc = "2.0"
        id      = 1
        method  = "getAccountInfo"
        params  = ["{{ args.address }}", { encoding = "base64" }]
      }
    }
  }

  result {
    decode = "json"
    output = "{{ result }}"
  }
}

command "get_latest_blockhash" {
  title       = "Get Latest Blockhash"
  summary     = "Fetch the latest blockhash for transaction signing"
  description = "Returns the latest blockhash and last valid block height."
  categories  = ["solana"]

  annotations {
    mode = "read"
  }

  param "rpc_url" {
    type        = "string"
    required    = false
    default     = "http://localhost:8899"
    description = "Solana RPC endpoint URL"
  }

  operation {
    protocol = "http"
    method   = "POST"
    url      = "{{ args.rpc_url }}"
    headers  = { "Content-Type" = "application/json" }

    body {
      kind = "json"
      value = {
        jsonrpc = "2.0"
        id      = 1
        method  = "getLatestBlockhash"
        params  = []
      }
    }
  }

  result {
    decode = "json"
    output = "{{ result }}"
  }
}

command "get_slot" {
  title       = "Get Current Slot"
  summary     = "Returns the current slot the node is processing"
  description = "Useful for checking cluster progress and confirming transactions."
  categories  = ["solana"]

  annotations {
    mode = "read"
  }

  param "rpc_url" {
    type        = "string"
    required    = false
    default     = "http://localhost:8899"
    description = "Solana RPC endpoint URL"
  }

  operation {
    protocol = "http"
    method   = "POST"
    url      = "{{ args.rpc_url }}"
    headers  = { "Content-Type" = "application/json" }

    body {
      kind = "json"
      value = {
        jsonrpc = "2.0"
        id      = 1
        method  = "getSlot"
        params  = []
      }
    }
  }

  result {
    decode = "json"
    output = "{{ result }}"
  }
}

command "get_transaction" {
  title       = "Get Transaction"
  summary     = "Fetch a confirmed transaction by signature"
  description = "Returns transaction details including logs, accounts, and instructions."
  categories  = ["solana"]

  annotations {
    mode = "read"
  }

  param "signature" {
    type        = "string"
    required    = true
    description = "Base58-encoded transaction signature"
  }

  param "rpc_url" {
    type        = "string"
    required    = false
    default     = "http://localhost:8899"
    description = "Solana RPC endpoint URL"
  }

  operation {
    protocol = "http"
    method   = "POST"
    url      = "{{ args.rpc_url }}"
    headers  = { "Content-Type" = "application/json" }

    body {
      kind = "json"
      value = {
        jsonrpc = "2.0"
        id      = 1
        method  = "getTransaction"
        params  = ["{{ args.signature }}", { encoding = "json", maxSupportedTransactionVersion = 0 }]
      }
    }
  }

  result {
    decode = "json"
    output = "{{ result }}"
  }
}

command "request_airdrop" {
  title       = "Request Airdrop"
  summary     = "Airdrop SOL to an address (devnet/localnet only)"
  description = "Requests an airdrop of the specified lamport amount. Only works on devnet and localnet."
  categories  = ["solana"]

  annotations {
    mode = "write"
  }

  param "address" {
    type        = "string"
    required    = true
    description = "Base58-encoded public key to receive the airdrop"
  }

  param "lamports" {
    type        = "integer"
    required    = false
    default     = 1000000000
    description = "Amount in lamports (default: 1 SOL = 1000000000)"
  }

  param "rpc_url" {
    type        = "string"
    required    = false
    default     = "http://localhost:8899"
    description = "Solana RPC endpoint URL"
  }

  operation {
    protocol = "http"
    method   = "POST"
    url      = "{{ args.rpc_url }}"
    headers  = { "Content-Type" = "application/json" }

    body {
      kind = "json"
      value = {
        jsonrpc = "2.0"
        id      = 1
        method  = "requestAirdrop"
        params  = ["{{ args.address }}", "{{ args.lamports }}"]
      }
    }
  }

  result {
    decode = "json"
    output = "{{ result }}"
  }
}

command "get_program_accounts" {
  title       = "Get Program Accounts"
  summary     = "Fetch all accounts owned by a program"
  description = "Returns all accounts owned by the specified program ID. Useful for finding all CarWash state accounts."
  categories  = ["solana"]

  annotations {
    mode = "read"
  }

  param "program_id" {
    type        = "string"
    required    = true
    description = "Base58-encoded program public key"
  }

  param "rpc_url" {
    type        = "string"
    required    = false
    default     = "http://localhost:8899"
    description = "Solana RPC endpoint URL"
  }

  operation {
    protocol = "http"
    method   = "POST"
    url      = "{{ args.rpc_url }}"
    headers  = { "Content-Type" = "application/json" }

    body {
      kind = "json"
      value = {
        jsonrpc = "2.0"
        id      = 1
        method  = "getProgramAccounts"
        params  = ["{{ args.program_id }}", { encoding = "base64" }]
      }
    }
  }

  result {
    decode = "json"
    output = "{{ result }}"
  }
}

command "get_signatures_for_address" {
  title       = "Get Signatures for Address"
  summary     = "Fetch recent transaction signatures for an account"
  description = "Returns confirmed transaction signatures that touched the given address, newest first. Useful for tracing activity on PDAs, wallets, or program accounts."
  categories  = ["solana"]

  annotations {
    mode = "read"
  }

  param "address" {
    type        = "string"
    required    = true
    description = "Base58-encoded public key to look up"
  }

  param "limit" {
    type        = "integer"
    required    = false
    default     = 10
    description = "Maximum number of signatures to return (default: 10)"
  }

  param "rpc_url" {
    type        = "string"
    required    = false
    default     = "http://localhost:8899"
    description = "Solana RPC endpoint URL"
  }

  operation {
    protocol = "http"
    method   = "POST"
    url      = "{{ args.rpc_url }}"
    headers  = { "Content-Type" = "application/json" }

    body {
      kind = "json"
      value = {
        jsonrpc = "2.0"
        id      = 1
        method  = "getSignaturesForAddress"
        params  = ["{{ args.address }}", { limit = "{{ args.limit }}" }]
      }
    }
  }

  result {
    decode = "json"
    output = "{{ result }}"
  }
}

command "get_minimum_balance_for_rent_exemption" {
  title       = "Get Minimum Rent-Exempt Balance"
  summary     = "Calculate minimum lamports for rent exemption"
  description = "Returns the minimum lamports required for an account of the given data size to be rent-exempt. Useful when creating or debugging PDA account creation."
  categories  = ["solana"]

  annotations {
    mode = "read"
  }

  param "data_size" {
    type        = "integer"
    required    = true
    description = "Account data size in bytes"
  }

  param "rpc_url" {
    type        = "string"
    required    = false
    default     = "http://localhost:8899"
    description = "Solana RPC endpoint URL"
  }

  operation {
    protocol = "http"
    method   = "POST"
    url      = "{{ args.rpc_url }}"
    headers  = { "Content-Type" = "application/json" }

    body {
      kind = "json"
      value = {
        jsonrpc = "2.0"
        id      = 1
        method  = "getMinimumBalanceForRentExemption"
        params  = ["{{ args.data_size }}"]
      }
    }
  }

  result {
    decode = "json"
    output = "{{ result }}"
  }
}
