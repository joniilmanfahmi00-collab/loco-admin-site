pub use super::_entities::post_tags::{ActiveModel, Entity, Model};
use sea_orm::entity::prelude::*;
pub type PostTags = Entity;

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {}
