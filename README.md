# Koinon Commons

Shared components for programs that use Pylon: device hosts, printers and scales, print
jobs, registration, and direct pairing. General principals, key ownership, grants,
scopes, lifecycle records and response components come from the
[Ankurah Commons](https://github.com/ankurah/commons).

This crate also holds components for tools that record time: worked time and the project it
belongs to, what it is billed at and to whom, and the files that records come from and go
to. In these, a space is a scope that carries `Space`, and a project is a scope within it.
A space names its owner in the Ankurah Commons' `Ownership`, and so does each project and
each record in it.

An installed Pylon app is a station. Its entity carries `Station` together with an
application `Principal` and `KeyOwnership`. A registration server is also an application
principal; its authority is recorded in shared `Grant` entities. Closing a grant is an
ordinary Ankurah event, and a receiver checks its local authority before acting.

A registration associates `ForApplication`, `Registration` and `StationAssignment` with
the Ankurah Commons' `ScopeMember`. A scope entity carries both `Scope` and `Title`.
Scopes may belong to several other scopes through
`subscope_of` edges; there is no fixed scope/sub-scope pair.

## Components and events

Each component uses `#[derive(Component)]` and names the `.evpack` file beside its source:

```rust
#[derive(Component, Debug, Clone, PartialEq)]
#[component(mint = "for_device.evpack", no_ffi)]
pub struct ForDevice {
    pub device: Ref<Device>,
}
```

Ankurah reads the file at compile time and installs its definitions on first use. There
is no model inventory, crate-wide mint tool or seeding call. Mint a new component
explicitly with Ankurah's `evpack mint` command and keep its output in source control.
Existing event identities are retained when only Rust paths or the file extension change.

A Pylon message is a signed Ankurah Stream. Its entry point combines the
request or response with the components for that operation. Stream and Core
use the same entity IDs for components and properties. For example,
`requests::component_id::<DoPrint>()` is also the operation ID in a grant.

The response entry point names the kind of collection. Its records are
entities in the same signed graph. A pairing response refers to the station
by ID, and each device's station reference resolves to that same entity.
Scope choices share scope entities across parents through `subscope_of` edges.
Catalog entries appear in matching order and can be anonymous. Registration
summaries contain one application and grant association per entity.

Each record is written once. Readers can use `Reader::observe()` to detect repeated
writes before using the completed graph. Only the enclosing message and its
authenticated connection establish who supplied the records.

`Media` stores finite distances in **metres**. Catalog and device-list readers
require a positive width and, for fixed stock, a positive height.

A printer's `document_formats` describes what its local print system accepts. Printer
fingerprints are descriptive hints; they do not grant a printer a language or replace
local device information when choosing raw pass-through versus conversion.

## Building

Cargo fetches the pinned Ankurah Commons revision and Ankurah 0.10.2.

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

MIT or Apache-2.0, at your option: `LICENSE-MIT` and `LICENSE-APACHE`.
