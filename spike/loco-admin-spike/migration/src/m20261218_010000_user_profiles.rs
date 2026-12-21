use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[derive(DeriveIden)]
enum UserProfiles {
    Table,
    Users,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "user_profiles",
            &[
                ("id", ColType::PkAuto),
                ("bio", ColType::TextNull),
                ("phone", ColType::StringNull),
            ],
            &[("user", "users")],
        )
        .await?;
        // One profile per user: the one-to-one is enforced by the database.
        m.create_index(
            Index::create()
                .name("idx-user_profiles-users")
                .table(UserProfiles::Table)
                .col(UserProfiles::Users)
                .unique()
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "user_profiles").await
    }
}
