use super::*;
use ankurah_commons::{
    property::{RefList, Timestamp},
    requests::{NotUnderstood, Refusal, Request, Response},
};
use koinon_commons::{
    authority::ForApplication,
    jobs::{Copies, ForDevice, PrintJob},
    registry::{ForGrant, Registration, StationAssignment},
    replies,
};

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
    let signing_key = ankurah::stream::SigningKey::from_bytes(&[7; 32]);
    let writer = Writer::in_memory(&signing_key);
    writer
        .insert_entry_point((
            Request { request_id },
            DoPrint {},
            ForDevice { device: Ref::new(printer_record()) },
            print.clone(),
            ForApplication { application: Ref::new(entity(30)) },
            ForGrant { grant: Ref::new(entity(31)) },
        ))
        .await?;
    let mut stream = writer.finish().await?;
    stream.extend_from_slice(document);
    let (graph, attachment) = Reader::new(stream.as_slice()).read_all().await?;
    graph.require_final_signature(&signing_key.verifying_key().to_bytes())?;
    let read = graph.entry_point()?;
    assert_eq!(request_operation(&read)?, component_id::<DoPrint>());
    let (request, _, device, job, application, grant) = read.get::<(Request, DoPrint, ForDevice, PrintJob, ForApplication, ForGrant)>()?;
    assert_eq!(request.request_id, request_id);
    assert_eq!(device.device.id()?, printer_record());
    assert_eq!(job, print);
    assert_eq!(application.application.id()?, entity(30));
    assert_eq!(grant.grant.id()?, entity(31));
    assert_eq!(ContentRef::to(attachment), job.document);
    let mut changed = attachment.to_vec();
    *changed.last_mut().unwrap() ^= 1;
    assert_ne!(ContentRef::to(&changed), job.document);
    Ok(())
}

#[tokio::test]
async fn a_registration_can_resolve_its_scope_in_the_same_stream() -> Outcome {
    use ankurah_commons::{
        records::Title,
        scopes::{Scope, ScopeMember},
    };
    let key = ankurah::stream::SigningKey::from_bytes(&[7; 32]);
    let stream = Writer::in_memory(&key);
    let scope = stream.insert((entity(40), (Scope {}, Title { title: "Workshop".into() }))).await?;
    stream
        .insert_entry_point((
            entity(50),
            (
                Registration { grant: Ref::new(entity(31)), registered: Timestamp::from_unix_millis(1_794_600_000_000) },
                ForApplication { application: Ref::new(entity(30)) },
                StationAssignment { station: Ref::new(station_record()) },
                ScopeMember { scope: scope.r() },
            ),
        ))
        .await?;
    let bytes = stream.finish().await?;
    let (graph, tail) = Reader::new(bytes.as_slice()).read_all().await?;
    assert!(tail.is_empty());
    graph.require_final_signature(&key.verifying_key().to_bytes())?;
    let registration = graph.entry_point()?;
    assert_eq!(registration.entity_id(), Some(entity(50)));
    let (registration, application, station, member) =
        registration.get::<(Registration, ForApplication, StationAssignment, ScopeMember)>()?;
    assert_eq!(registration.grant.id()?, entity(31));
    assert_eq!(application.application.id()?, entity(30));
    assert_eq!(station.station.id()?, station_record());
    let (_, title) = graph.resolve(&member.scope)?.get::<(Scope, Title)>()?;
    assert_eq!(title.title, "Workshop");
    Ok(())
}

#[test]
fn an_unknown_mandatory_operation_is_reported_with_its_full_component_id() -> Outcome {
    let request_id = Ulid::new();
    use ankurah_commons::requests::AuthToken;
    let request = message((Request { request_id }, AuthToken { format: entity(99), credential: vec![] }));
    let refused = request_operation(&request).unwrap_err();
    let RequestShapeError::NotUnderstood { components } = refused else { panic!("unexpected refusal {refused}") };
    assert_eq!(components, [component_id::<AuthToken>()]);
    let (correlation, _) = request.get::<(Request, AuthToken)>()?;
    assert_eq!(correlation.request_id, request_id);
    let response = message((
        Response { request_id },
        Refusal { code: replies::NOT_UNDERSTOOD.into(), message: "unknown operation".into() },
        NotUnderstood { components: RefList(components) },
    ));
    let (answered, refusal, unknown) = response.get::<(Response, Refusal, NotUnderstood)>()?;
    assert_eq!(answered.request_id, request_id);
    assert_eq!(refusal.code, replies::NOT_UNDERSTOOD);
    assert_eq!(unknown.components.0, [component_id::<AuthToken>()]);
    Ok(())
}
