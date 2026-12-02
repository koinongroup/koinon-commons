# Koinon Commons

Shared components for programs that use Pylon: device hosts, printers and scales, print
jobs, registration, and direct pairing. General principals, key ownership, grants,
scopes, lifecycle records and response components come from the
[Ankurah Commons](https://github.com/ankurah/commons).

An installed Pylon app is a station. Its entity carries `Station` together with an
application `Principal` and `KeyOwnership`. A registration server is also an application
principal; its authority is recorded in shared `Grant` entities. Closing a grant is an
ordinary Ankurah event, and a receiver checks its local authority before acting.

A registration associates `ForApplication`, `Registration` and `StationAssignment` with
the Ankurah Commons' `ScopeMember`. Scopes may belong to several other scopes through
`subscope_of` edges; there is no fixed scope/sub-scope pair.

## Components and events

Each component uses `#[derive(Component)]` and names the `.evpack` file beside its source:

```rust
#[derive(Component, EnvelopeComponent)]
#[component(mint = "for_device.evpack")]
pub struct ForDevice {
    pub device: Ref<Device>,
}
```

Ankurah reads the file at compile time and installs its definitions on first use. There
is no model inventory, crate-wide mint tool or seeding call. Mint a new component
explicitly with Ankurah's `evpack mint` command and keep its output in source control.
Existing event identities are retained when only Rust paths or the file extension change.

The envelope lives in `ankurah_commons::envelope`. Its component and property keys are
full entity IDs. `EnvelopeComponent::id()` returns a component's minted identity; no
permanent numeric property assignments are declared in source. Private temporary event
synchronization belongs to the application, rather than either Commons.

`Media` stores finite distances in **metres**; catalog and device-list readers require
positive width and, for fixed stock, positive height. Its model and property IDs are
new, distinct from the earlier `devices.media` definitions that stored millimetres.
Applications migrating old stores must convert those values explicitly; old events must
never be reinterpreted as metres.

A printer's `document_formats` describes what its local print system accepts. Printer
fingerprints are descriptive hints; they do not grant a printer a language or replace
local device information when choosing raw pass-through versus conversion.

## Building

The crate and applications using it pin the same Ankurah revision as the Ankurah Commons.

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

MIT or Apache-2.0, at your option: `LICENSE-MIT` and `LICENSE-APACHE`.
