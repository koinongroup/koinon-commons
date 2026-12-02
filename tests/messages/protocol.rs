use super::*;
use ankurah_commons::{
    envelope::{message, EncodeError, PropertyReader, PropertyWriter, Signature},
    property::{RefList, Timestamp},
    requests::{NotUnderstood, Refusal, Request, Response},
};
use ed25519_dalek::Signer;
use koinon_commons::{
    authority::ForApplication,
    jobs::{Copies, ForDevice, PrintJob},
    registry::{ForGrant, Registration, StationAssignment},
    replies,
};

const LIMIT: u32 = 1 << 20;

#[tokio::test]
async fn a_signed_print_keeps_its_principal_grant_and_attachment() -> Outcome {
    let document = b"^XA^FO20,20^FDTest^FS^XZ";
    let request_id = Ulid::new();
    let print = PrintJob {
        job_id: "label-1".into(),
        document_format: MimeType::new("application/x-zpl2")?,
        copies: Copies::new(1)?,
        document: ContentRef::to(document),
    };
    let mut envelope = Envelope::new((
        Request { request_id },
        DoPrint {},
        ForDevice { device: Ref::new(printer_record()) },
        print.clone(),
        ForApplication { application: Ref::new(entity(30)) },
        ForGrant { grant: Ref::new(entity(31)) },
    ))?;
    let signing_key = SigningKey::from_bytes(&[7; 32]);
    let identity = PublicKey::from(signing_key.verifying_key()).identity();
    envelope.add_signature(&identity, &Signature::Ed25519(signing_key.sign(&envelope.signed_bytes(&identity)).to_bytes()))?;
    let mut stream = Vec::new();
    message::write_with_attachment(&mut stream, &envelope, document.len() as u64, &mut document.as_slice()).await?;
    let mut reader = stream.as_slice();
    let read = message::read_envelope(&mut reader, LIMIT, &Limits::default()).await?;
    assert!(read.is_signed_by(&identity));
    assert_eq!(request_operation(&read)?, DoPrint::id());
    let (request, _, device, job, application, grant) = read.get::<(Request, DoPrint, ForDevice, PrintJob, ForApplication, ForGrant)>()?;
    assert_eq!(request.request_id, request_id);
    assert_eq!(device.device.id(), printer_record());
    assert_eq!(job, print);
    assert_eq!(application.application.id(), entity(30));
    assert_eq!(grant.grant.id(), entity(31));
    let mut attachment = Vec::new();
    message::read_attachment(&mut reader, &job.document, 1024, &mut attachment).await?;
    assert_eq!(attachment, document);

    let mut changed = stream.clone();
    *changed.last_mut().unwrap() ^= 1;
    let mut changed = changed.as_slice();
    message::read_envelope(&mut changed, LIMIT, &Limits::default()).await?;
    assert!(matches!(
        message::read_attachment(&mut changed, &job.document, 1024, &mut Vec::new()).await,
        Err(message::ReceiveError::WrongHash)
    ));
    Ok(())
}

#[test]
fn registration_rows_refer_to_shared_principals_grants_and_scopes() -> Outcome {
    let row_id = entity(50);
    let mut rows = EntityRows::builder();
    rows.push(
        Some(row_id),
        (
            Registration { grant: Ref::new(entity(31)), registered: Timestamp::from_unix_millis(1_794_600_000_000) },
            ForApplication { application: Ref::new(entity(30)) },
            StationAssignment { station: Ref::new(station_record()) },
            ankurah_commons::scopes::ScopeMember { scope: Ref::new(entity(40)) },
        ),
    )?;
    let decoded = rows.build().decode(&Limits::default())?;
    let row = decoded.iter().next().unwrap();
    assert_eq!(row.entity_id(), Some(row_id));
    let (registration, application, station, scope) =
        row.get::<(Registration, ForApplication, StationAssignment, ankurah_commons::scopes::ScopeMember)>()?;
    assert_eq!(registration.grant.id(), entity(31));
    assert_eq!(application.application.id(), entity(30));
    assert_eq!(station.station.id(), station_record());
    assert_eq!(scope.scope.id(), entity(40));
    Ok(())
}

// A marker from a future protocol, absent from this build's operation selector.
struct FutureOperation;
impl EnvelopeComponent for FutureOperation {
    fn id() -> EntityId {
        entity(99)
    }
    const MUST_UNDERSTAND: bool = true;
    fn write_properties(&self, _: &mut PropertyWriter) -> Result<(), EncodeError> {
        Ok(())
    }
    fn read_properties(_: &PropertyReader<'_>) -> Result<Self, ReadError> {
        Ok(Self)
    }
}

#[test]
fn an_unknown_mandatory_operation_is_reported_with_its_full_component_id() -> Outcome {
    let request_id = Ulid::new();
    let request = Envelope::new((Request { request_id }, FutureOperation))?;
    let refused = request_operation(&request).unwrap_err();
    let RequestShapeError::NotUnderstood { components } = refused else { panic!("unexpected refusal {refused}") };
    assert_eq!(components, [FutureOperation::id()]);
    let (correlation, _) = request.get_and_not_understood::<Request>()?;
    assert_eq!(correlation.request_id, request_id);
    let response = Envelope::new((
        Response { request_id },
        Refusal { code: replies::NOT_UNDERSTOOD.into(), message: "unknown operation".into() },
        NotUnderstood { components: RefList(components) },
    ))?;
    let (answered, refusal, unknown) = response.get::<(Response, Refusal, NotUnderstood)>()?;
    assert_eq!(answered.request_id, request_id);
    assert_eq!(refusal.code, replies::NOT_UNDERSTOOD);
    assert_eq!(unknown.components.0, [FutureOperation::id()]);
    Ok(())
}
