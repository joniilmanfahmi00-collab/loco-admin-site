use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        // Role of an admin user, shown and edited through the users resource.
        m.alter_table(
            Table::alter()
                .table(Users::Table)
                .add_column_if_not_exists(ColumnDef::new(Users::Role).string().null())
                .to_owned(),
        )
        .await?;
        // Key/value application settings, managed through the settings resource.
        create_table(
            m,
            "settings",
            &[
                ("id", ColType::PkAuto),
                ("key", ColType::StringUniq),
                ("value", ColType::StringNull),
            ],
            &[],
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "settings").await?;
        m.alter_table(
            Table::alter()
                .table(Users::Table)
                .drop_column(Users::Role)
                .to_owned(),
        )
        .await
    }
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Role,
}
