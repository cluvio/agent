# Security Overview

An agent connects and maintains a single connection to the Cluvio servers. The server is
configured with the `host` key setting in the `[server]` section of the configuration file,
e.g `gateway.us.cluvio.com`.

## TLS

The connection between Cluvio and the agent is using TLSv1.3 over TCP. As key exchange
protocol X25519 is used (ephemeral elliptic curve diffie hellman over curve 25519). The
ciphersuite is `CHACHA20_POLY1305_SHA256`, i.e. bulk encryption uses as AEAD cipher
ChaCha20 with Poly1305. Once the TLS handshake completes successfully, the Cluvio server
has authenticated itself to the agent.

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
addresses. The agent can be configured to allow only some, with the top-level `allowed-addresses`
key in its configuration file (it must appear before the `[server]` section):

```toml
allowed-addresses = ["10.0.0.0/8", "db.example.internal", "*.example.internal"]
```

Each entry is one of:

- an IP network in CIDR notation, which allows upstream IP addresses within it;
- a DNS name, which allows exactly that name;
- a DNS pattern such as `*.example.internal`, which allows the names it matches according to
https://datatracker.ietf.org/doc/html/rfc6265#section-5.1.3.

An upstream address is allowed if it matches any entry. Should it match none, the agent does not
attempt to connect to it. Cluvio sends either an IP address or a DNS name, depending on how the
database host was entered in Cluvio. An IP address is only ever compared with IP networks, and a
DNS name only with names and patterns. A name that is allowed is resolved with the agent's system
resolver and connected to whatever addresses it resolves to, so a DNS entry trusts that resolver
to answer for the names it covers. To restrict the agent to IP networks alone, list only networks
and enter database hosts in Cluvio as IP addresses: every DNS name is then refused.

The agent refuses to start if its configuration file contains a key it does not know.


[1]: https://nacl.cr.yp.to/box.html

