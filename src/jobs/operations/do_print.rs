use ankurah::Component;

/// A signed request to print. The entry point carries the request, device
/// reference, job and authorization components. The document follows the
/// signed stream as an attachment. Its length and hash are part of the job.
///
/// The station checks authority before reading the document and again before
/// printing. It rejects a length or digest mismatch as `bad_request`. A grant
/// withdrawn during transfer results in `not_authorized`.
///
/// It is answered with `Response` and the job's `JobAttempt`, with a `JobFailure` beside them when
/// the attempt failed. The station records the job before it hands it to the printer. A repeat of
/// a job it sent prints nothing a second time, and is answered with the job's attempt as recorded;
/// a failed attempt is retried only when non-delivery is established. An uncertain outcome is
/// reconciled with the system spooler before any resend. A request under the job's id that asks
/// for something else, another device, format, number of copies or document, is
/// refused as `bad_request`. It is refused as `unsupported` on a device that is no printer, or for
/// a document in a format the printer's `document_formats` do not list, and as
/// `device_unavailable` when the printer cannot take work now.
///
/// A receiver must understand it, so that one that does not know it refuses the request, naming
/// it.
#[derive(Component, Debug, Clone, PartialEq)]
#[component(mint = "do_print.evpack")]
#[component(no_ffi)]
#[component(must_understand)]
pub struct DoPrint {}
