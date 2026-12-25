//! Projects among other scopes, and the colour a person gives one.

use ankurah::View;
use ankurah_commons::records::Title;
use koinon_commons::{records::Color, work::Project};

use crate::*;

#[tokio::test]
async fn a_project_is_a_scope_that_a_query_tells_from_a_space() -> Outcome {
    on_each_engine(async |context| {
        make(&context, (Scope {}, Title { title: "A space".into() }, created())).await?;
        make(&context, (Project {}, Scope {}, Title { title: "A project".into() }, created())).await?;
        assert_eq!(context.fetch::<(Scope, Title)>("true").await?.len(), 2, "both are scopes");

        let projects = context.fetch::<(Project, Scope, Title, Created)>(("by = ?", worker())).await?;
        let titles = projects.iter().map(|(_, _, title, _)| title.title()).collect::<Result<Vec<_>, _>>()?;
        assert_eq!(titles, ["A project"]);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_project_can_lose_its_colour() -> Outcome {
    on_each_engine(async |context| {
        make(&context, (Project {}, Color { color: Some("#2f6f4f".into()) })).await?;
        let found = context.fetch::<(Project, Color)>("color = '#2f6f4f'").await?;
        assert_eq!(found.len(), 1);

        let transaction = context.begin();
        found[0].1.edit(&transaction)?.color()?.set(&None)?;
        transaction.commit().await?;
        let found = context.fetch::<(Project, Color)>("color IS NULL").await?;
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1.to_model()?, Color { color: None });
        Ok(())
    })
    .await
}
