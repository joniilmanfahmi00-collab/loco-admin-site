#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;
mod m20220101_000001_users;

mod m20261217_125223_posts;
mod m20261217_134953_audit_logs;
mod m20261218_000707_customers;
mod m20261218_001211_orders;
mod m20261218_010000_user_profiles;
mod m20261218_020000_tags;
mod m20261218_020100_post_tags;
mod m20261219_000000_user_roles_and_settings;
mod m20261220_000000_post_metadata;
mod m20261220_010000_post_attachment;
mod m20261220_020000_post_line_items;
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_users::Migration),
            Box::new(m20261217_125223_posts::Migration),
            Box::new(m20261217_134953_audit_logs::Migration),
            Box::new(m20261218_000707_customers::Migration),
            Box::new(m20261218_001211_orders::Migration),
            Box::new(m20261218_010000_user_profiles::Migration),
            Box::new(m20261218_020000_tags::Migration),
            Box::new(m20261218_020100_post_tags::Migration),
            Box::new(m20261219_000000_user_roles_and_settings::Migration),
            Box::new(m20261220_000000_post_metadata::Migration),
            Box::new(m20261220_010000_post_attachment::Migration),
            Box::new(m20261220_020000_post_line_items::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
