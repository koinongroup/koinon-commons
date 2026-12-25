//! Spaces and the projects in them, and the colour a person gives a project.

use ankurah::View;
use ankurah_commons::records::Title;
use koinon_commons::{records::Color, scopes::Space, work::Project};

use crate::*;

#[tokio::test]
async fn a_query_tells_a_space_from_a_project_though_both_are_scopes_with_an_owner() -> Outcome {
    on_each_engine(async |context| {
        make(&context, (Space {}, Scope {}, Title { title: "A space".into() }, owned(), created())).await?;
        make(&context, (Project {}, Scope {}, Title { title: "A project".into() }, owned(), created())).await?;
        assert_eq!(context.fetch::<(Scope, Ownership)>(("owner = ?", owner())).await?.len(), 2, "both have an owner");

        let of_the_owner = ("owner = ? AND by = ?", owner(), worker());
        let spaces = context.fetch::<(Space, Scope, Title, Ownership, Created)>(of_the_owner).await?;
        assert_eq!(spaces.iter().map(|(_, _, title, ..)| title.title()).collect::<Result<Vec<_>, _>>()?, ["A space"]);
        let projects = context.fetch::<(Project, Scope, Title, Ownership, Created)>(of_the_owner).await?;
        assert_eq!(projects.iter().map(|(_, _, title, ..)| title.title()).collect::<Result<Vec<_>, _>>()?, ["A project"]);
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
