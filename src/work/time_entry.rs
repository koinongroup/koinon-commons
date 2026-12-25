use ankurah::Component;
use serde::{Deserialize, Serialize};

/// A stretch of time that one principal spent on something. This component has no
/// property of its own and marks its entity as a time entry. One that is also a `Template`
/// is no time spent, but a saved entry that others are made like.
///
/// Who spent the time is `PerformedBy`, when is `Span`, in which time zone is
/// `TimeZone`, how the times came to be known is `Capture`, the project or space
/// it belongs to is the Ankurah Commons' `ScopeMember`, and whose record it is, the owner
/// of that project or space, is the Ankurah Commons' `Ownership`, all on the same entity.
/// What the work was is the Ankurah Commons' `Title`, with its `Description` for anything
/// longer; the record it was spent on, in any application, is `About`; its tags are the
/// Ankurah Commons' `Labels`.
///
/// Each end of its span is written once: the start as the entry is made, and the end when the
/// time is over. A different start or end is a new entry that carries `Replaces`.
///
/// A time entry that is no `Template` counts as time spent while it is not closed by the Ankurah
/// Commons' `Closed`, and while the Ankurah Commons' `Acceptance`, if it carries one, says
/// `accepted`: whoever adds up entries leaves out what is not accepted. How one was closed is
/// `Closed`'s outcome: `superseded` when another took its place, or two where it was split;
/// `deleted` by a person, or `discarded` when they threw it away as a running timer; `undone` with
/// the import that brought it in. One that was put forward for an answer and not accepted ends with
/// a word of its own.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "time_entry.evpack")]
#[component(no_ffi)]
pub struct TimeEntry {}
