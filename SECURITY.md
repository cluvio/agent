# Security Overview

An agent connects and maintains a single connection to the Cluvio servers. The server is
configured with the `host` key setting in the `[server]` section of the configuration file,
e.g `gateway.us.cluvio.com`.

## TLS

The connection between Cluvio and the agent uses TLS 1.3 over TCP.
The agent offers these cipher suites and key exchange groups, in order of
preference, and the Cluvio server picks the first one it supports:

- cipher suites, rustls's defaults for its `aws-lc-rs` provider: `TLS_AES_256_GCM_SHA384`,
  `TLS_AES_128_GCM_SHA256`, `TLS_CHACHA20_POLY1305_SHA256`;
- key exchange groups: `X25519MLKEM768`, `x25519`, `secp256r1`, `secp384r1`.

Once the TLS handshake completes successfully, the Cluvio server has authenticated itself to the agent.

## Authentication

An agent uses a single keypair for authentication purposes. The secret key is stored in
its configuration file and does not leave the system for authentication. The public key
is registered with Cluvio and is used for agent identification as well as for authentication.

The authentication protocol is based on a challenge-response approach. When an agent has
established the TLS connection to the server, the latter generates a random nonce and
encrypts it against the agent's public key. The agent is expected to send back the decrypted
value to the server to prove the possession of the corresponding private key.
If the agent fails to do so, the connection is terminated by the server. The nonce encryption
uses the "sealed boxes" encryption scheme used by libsodium, i.e the ciphertext has this
format:

```
ephemeral_pk || box(m, recipient_pk, ephemeral_sk, nonce=blake2b(ephemeral_pk || recipient_pk))
```

where

- `ephemeral_pk` is the public key part of an ephemeral keypair.
- `ephemeral_sk` is the private key part of an ephemeral keypair.
- `recipient_pk` is the public key of the agent.
- `m` is the nonce value
- `blake2b` is the BLAKE 2b cryptographic hash function.
- `box` is the [`crypto_box`][1] public key authenticated scheme from [NaCl][1] combining X25519
  as key exchange protocol with ChaCha20Poly1305 as AEAD cipher.

## Authorisation

After successful authentication of the agent, the Cluvio server checks that the agent has actually been registered with the
system. If not, the connection is terminated, otherwise the connection is fully established and
application protocol traffic is allowed.

## Upstream connections

The Cluvio Server instructs the agent to open a connection to upstream systems, bidirectionally
forwarding traffic from upstream to Cluvio. By default there are no restrictions on upstream
addresses the agent connects to. To restrict the agent to specific upstream IP addresses or
hostnames use the top-level `allowed-addresses` config key in the configuration file
(it must appear before the `[server]` section). For example:

```toml
allowed-addresses = ["10.0.0.0/8", "db.example.internal", "*.example.internal"]
```

Each entry is one of:

- An IP network in CIDR notation.
- A DNS name.
- A DNS pattern such as `*.example.internal`, which allows the names it matches according to
https://datatracker.ietf.org/doc/html/rfc6265#section-5.1.3.

An upstream address is allowed if it matches any entry in the list. Should it match none, the agent
does not attempt to connect to it. Cluvio servers send either an IP address or a DNS name, depending
on how the database host was entered in Cluvio. An IP address is only ever compared with IP
networks, and a DNS name only with names and patterns. A name that is allowed is resolved with the
agent's system resolver and connected to whatever addresses it resolves to, so a DNS entry trusts
that resolver to answer for the names it covers. To restrict the agent to IP networks alone, list
only networks and enter database hosts in Cluvio as IP addresses: every DNS name is then refused.

The agent refuses to start if its configuration file contains a key it does not know.

## Reporting a vulnerability

Report vulnerabilities privately through GitHub's
[private vulnerability reporting](https://github.com/cluvio/agent/security/advisories/new) for this
repository, not in a public issue. There is no bug bounty.

### In scope

A defect in the agent that lets a party other than the authenticated Cluvio server affect it, or
that breaks a guarantee this document makes. For example:

- Connecting to, or relaying traffic for, anyone other than a Cluvio server.
- The agent connecting to an upstream address that matches no entry of a configured
  `allowed-addresses`.
- Disclosure of the agent's secret key without direct access to the agent host's file system.
- Memory-safety defects, or crashes that a party without control of a Cluvio server can trigger.

### Out of scope

- Behaviour that requires control of Cluvio's servers. The agent is designed to connect where the
  authenticated Cluvio server asks it to, based on the Cluvio user's datasource configuration and
  within the bounds of what `allowed-addresses` allows.
- Documented behaviour, including that upstream addresses are unrestricted by default and that a
  DNS entry in `allowed-addresses` trusts the system resolver (see
  [Upstream connections](#upstream-connections)).
- Missing hardening or defence in depth with no demonstrated way to exploit it.
- Attacks that require write access to the agent's configuration file or administrative access to
  the machine it runs on.
- Vulnerabilities in dependencies that you have not shown to affect the agent. Report those
  upstream.
- Output of automated scanners or code-review tools that has not been reproduced against a running
  agent.

### What a report needs

- The agent version, and the platform it ran on.
- A reproduction against an agent built from this repository: what you sent, what the agent did,
  and what it should have done instead.
- What an attacker gains, and what they need to have before they start.

Do not send traffic to Cluvio's servers or to agents you do not run.

[1]: https://nacl.cr.yp.to/box.html

