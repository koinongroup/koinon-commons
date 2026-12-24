use ankurah::Component;
use serde::{Deserialize, Serialize};

/// How far the import run on this entity has come. The import writes it, and whoever keeps or
/// undoes the import; what a person later does to single records does not.
///
/// `stage` is one word in snake case, and only goes forward. `coming_in`: records are still being
/// brought in, or the import broke off meanwhile. `in_place`: this run brings in nothing more,
/// because it has finished, or because someone keeps what had come when it stopped.
/// `being_undone`, which may follow either: those of the records that name the run in the Ankurah
/// Commons' `Via` which are still open are being taken out, with the outcome `undone` in the
/// Ankurah Commons' `Closed`, until none is open and the run itself is closed; a closed run stays
/// at this. While it is anything but `in_place`, or a word you do not know, do not bill or total
/// the records that name the run as if they were all there. While any import run in the same scope
/// is `coming_in`, do not bill the records of the other import runs there either: they may be
/// parts of the same time.
///
/// Of the records that name the run, `brought_in` is how many it made from its file, whatever
/// became of them since. What it made besides, such as projects and clients, does not name it, is
/// not counted and stays when it is undone. Corrections and splits made later name the run too and
/// are not counted, nor is the export run that stands for time billed before.
///
/// `planned` is how many it set out to make, less those it had found to be there already when it
/// last wrote its counts; a run that was stopped before it wrote them again may count some that
/// were there. A run in place with as many brought in as planned has finished. One with fewer was
/// kept in part; a later run of the same `File` may have brought the rest.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "import_progress.evpack")]
#[component(no_ffi)]
pub struct ImportProgress {
    #[active_type(LWW)]
    pub stage: String,
    pub brought_in: i64,
    pub planned: i64,
}
