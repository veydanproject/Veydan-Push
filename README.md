# VPush

Push server of Veydan: watches Nostr relays for the users who registered and
wakes their devices when something arrives for them.

The server never sees message contents. It sees that an encrypted event
addressed to a user appeared on a relay, and tells the user's device.

Devices register, relays are watched, and a message on a relay becomes a
push the phone opens itself: through FCM on Android, through APNs on the
iPhone (and a VoIP push for an incoming call). A server of one's own, which
holds no key of the apps of Veydan, wakes them through a push server of the
network acting as a gateway.

## Layout

```
crates/vpush-proto    what the server and its clients exchange (serde only)
crates/vpush-server   the server, as a library
crates/vpush          the binary: server and admin command line in one file
deploy/               systemd unit, example config, example deploy settings
scripts/              build, deploy, rollback
golden/               examples of the protocol, the contract with the clients
spec/                 the protocol for clients, and how to run the server
```

The protocol a client speaks is in [spec/protocol.md](spec/protocol.md);
running, logging and every setting are in
[spec/operations.md](spec/operations.md).

## Working on it

```
make test            unit tests and tests of the real binary
make check           clippy, warnings are errors
make run             the server, here, with vpush.toml next to the Makefile
make ctl ARGS="log set relay=debug --for 15m"
```

The Rust version is the one `rust-toolchain.toml` names.

## Putting it on a server

Once per server:

```
cp deploy/deploy.example deploy.env     # the address and the login
make bootstrap                          # user, directories, systemd unit
```

Then set `public_url` in `/opt/vpush/etc/vpush.toml` on the server.

Every release:

```
make deploy
```

It builds one static binary, sends it, lets the new binary read the live
config, saves the database, switches, and waits for the health check. A
release that does not answer is replaced by the previous one, and the command
fails.

```
make status          which release runs, is it alive
make logs            follow the log
make rollback        back to the release before this one
make server-ctl ARGS="log set relay=debug --for 15m"
```

## Licence

VPush is free and open-source software under the GNU Affero General Public
License, version 3 (`AGPL-3.0-only`), the licence of every part of Veydan:
[LICENSE](LICENSE) is the text that counts, [NOTICE.md](NOTICE.md) holds the
copyright, the additional terms and the commercial licence, and
[LICENSE-SUMMARY.md](LICENSE-SUMMARY.md) says it in short. In plain words:
you may run the server, for yourself or for anyone, and read, build, change
and share this source; whoever runs a changed version for other people over
a network gives them its source under the same licence. The crates the server is built from are listed with their
licences in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

Developed by Rookbeam Technologies LLC, USA
