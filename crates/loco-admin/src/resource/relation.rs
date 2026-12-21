//! Relation managers - belongs-to (many-to-one), has-many (one-to-many),
//! has-one (one-to-one), and belongs-to-many (many-to-many).
//!
//! A relation is declared on a resource with the entity columns involved. The
//! admin form renders a searchable select backed by async search endpoints, a
//! selected-record preview, and a clearable selection for nullable columns;
//! has-many and belongs-to-many relations render a related table (the latter
//! with attach/detach); has-one relations render a related-record card with
//! create/edit actions. Related records are looked up through the same
//! explicit column allowlist as everything else - no schema introspection.

use async_trait::async_trait;
use loco_rs::auth::jwt::UserClaims;
use loco_rs::prelude::*;
use sea_orm::{IdenStatic, QuerySelect, QueryTrait, Value};
use serde::Serialize;

use crate::error::{AdminError, AdminResult};
use crate::resource::{
    sea_orm_resource::{apply_form_fields, value_display, value_from_input},
    Action, AllowAuthenticated, FieldError, FieldView, Form, FormInput, FormOutcome, Policy,
    RecordPage, RecordView, Table,
};

/// Maximum options returned by one relation search.
pub const MAX_OPTIONS: u64 = 10;

/// One selectable related record.
#[derive(Debug, Clone, Serialize)]
pub struct OptionView {
    /// Primary-key string of the related record.
    pub id: String,
    /// Human-readable label.
    pub label: String,
}

/// Static description of a relation, used to render the form widget.
#[derive(Debug, Clone, Serialize)]
pub struct RelationConfigView {
    /// Relation name (URL segment).
    pub name: String,
    /// Human-readable label.
    pub label: String,
    /// Foreign-key column name on the owning resource.
    pub fk: String,
    /// Whether the selection can be cleared.
    pub nullable: bool,
}

/// Type-erased relation manager.
#[async_trait]
pub trait RelationOps: Send + Sync {
    /// Relation name.
    fn name(&self) -> &str;
    /// Human-readable label.
    fn label(&self) -> &str;
    /// Foreign-key column name on the owning resource.
    fn fk(&self) -> &str;
    /// Whether clearing the selection is allowed.
    fn nullable(&self) -> bool;
    /// Whether `principal` may select related records.
    fn can_select(&self, principal: &UserClaims) -> bool;
    /// Search related records (bounded by [`MAX_OPTIONS`]).
    async fn options(&self, db: &DatabaseConnection, query: &str) -> AdminResult<Vec<OptionView>>;
    /// Preview one related record by primary-key string.
    async fn preview(&self, db: &DatabaseConnection, id: &str) -> AdminResult<Option<OptionView>>;
}

/// A many-to-one relation declared on a resource.
pub struct BelongsTo<E, R>
where
    E: EntityTrait,
    R: EntityTrait,
{
    name: String,
    label: String,
    fk: E::Column,
    target_pk: R::Column,
    label_column: R::Column,
    search_columns: Vec<R::Column>,
    nullable: bool,
    policy: Box<dyn Policy>,
}

impl<E, R> BelongsTo<E, R>
where
    E: EntityTrait,
    R: EntityTrait,
{
    /// Declare a belongs-to relation.
    ///
    /// - `name`: URL segment and template key (e.g. `customer`).
    /// - `label`: human label (e.g. `Customer`).
    /// - `fk`: foreign-key column on `E`.
    /// - `target_pk`: primary-key column of `R` (used in ids).
    /// - `label_column`: column of `R` shown to the user.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        label: impl Into<String>,
        fk: E::Column,
        target_pk: R::Column,
        label_column: R::Column,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            fk,
            target_pk,
            label_column,
            search_columns: Vec::new(),
            nullable: false,
            policy: Box::new(AllowAuthenticated),
        }
    }

    /// Columns matched by the search query (defaults to the label column).
    #[must_use]
    pub fn search(mut self, columns: Vec<R::Column>) -> Self {
        self.search_columns = columns;
        self
    }

    /// Allow clearing the selection (nullable foreign key).
    #[must_use]
    pub fn nullable(mut self) -> Self {
        self.nullable = true;
        self
    }

    /// Install an authorization policy for selecting related records.
    #[must_use]
    pub fn policy(mut self, policy: impl Policy + 'static) -> Self {
        self.policy = Box::new(policy);
        self
    }
}

#[async_trait]
impl<E, R> RelationOps for BelongsTo<E, R>
where
    E: EntityTrait + Send + Sync + 'static,
    R: EntityTrait + Send + Sync + 'static,
    R::Model: Send + Sync,
{
    fn name(&self) -> &str {
        &self.name
    }

    fn label(&self) -> &str {
        &self.label
    }

    fn fk(&self) -> &str {
        self.fk.as_str()
    }

    fn nullable(&self) -> bool {
        self.nullable
    }

    fn can_select(&self, principal: &UserClaims) -> bool {
        self.policy.can(principal, Action::View)
    }

    async fn options(&self, db: &DatabaseConnection, query: &str) -> AdminResult<Vec<OptionView>> {
        let mut select = R::find().order_by_asc(self.label_column).limit(MAX_OPTIONS);

        let query = query.trim();
        if !query.is_empty() {
            let mut search_columns = self.search_columns.iter();
            let mut condition = Condition::any().add(
                search_columns
                    .next()
                    .unwrap_or(&self.label_column)
                    .contains(query),
            );
            for column in search_columns {
                condition = condition.add(column.contains(query));
            }
            select = select.filter(condition);
        }

        let models = select
            .all(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;

        Ok(models
            .iter()
            .map(|model| OptionView {
                id: value_display(&model.get(self.target_pk)),
                label: value_display(&model.get(self.label_column)),
            })
            .collect())
    }

    async fn preview(&self, db: &DatabaseConnection, id: &str) -> AdminResult<Option<OptionView>> {
        let pk = value_from_input(self.target_pk.def().get_column_type(), id)
            .map_err(|msg| AdminError::Validation(format!("invalid id: {msg}")))?;
        let model = R::find()
            .filter(self.target_pk.eq(pk))
            .one(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        Ok(model.map(|model| OptionView {
            id: value_display(&model.get(self.target_pk)),
            label: value_display(&model.get(self.label_column)),
        }))
    }
}

/// Static description of a has-many relation, used to render its section.
#[derive(Debug, Clone, Serialize)]
pub struct HasManyConfigView {
    /// Relation name (URL segment).
    pub name: String,
    /// Human-readable label.
    pub label: String,
    /// Foreign-key column on the related entity.
    pub fk: String,
    /// Whether attaching existing records is offered.
    pub allow_attach: bool,
    /// Optional base path of the related resource (enables "Open" links).
    pub record_path: Option<String>,
    /// Columns shown in the related table.
    pub columns: Vec<crate::resource::ColumnView>,
}

/// Type-erased has-many relation manager.
#[async_trait]
pub trait HasManyOps: Send + Sync {
    /// Relation name.
    fn name(&self) -> &str;
    /// Human-readable label.
    fn label(&self) -> &str;
    /// Foreign-key column name on the related entity.
    fn fk(&self) -> &str;
    /// Whether attaching existing records is offered.
    fn allow_attach(&self) -> bool;
    /// Whether `principal` may view/attach related records. Defaults to any
    /// authenticated principal.
    fn can_select(&self, _principal: &UserClaims) -> bool {
        true
    }
    /// Optional base path of the related resource.
    fn record_path(&self) -> Option<&str>;
    /// Columns shown in the related table.
    fn columns(&self) -> Vec<crate::resource::ColumnView>;
    /// One page of related records for `parent`.
    async fn page(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        page: u64,
        per_page: u64,
        query: &str,
    ) -> AdminResult<RecordPage>;
    /// Search attachable records (not yet related to `parent`).
    async fn attach_options(
        &self,
        db: &DatabaseConnection,
        parent: &Value,
        query: &str,
    ) -> AdminResult<Vec<OptionView>>;
    /// Attach `related_id` to `parent` by setting the foreign key.
    async fn attach(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        related_id: &str,
    ) -> AdminResult<()>;
}

/// A one-to-many relation declared on a resource.
pub struct HasMany<E, R>
where
    E: EntityTrait,
    R: EntityTrait,
{
    name: String,
    label: String,
    fk: R::Column,
    target_pk: R::Column,
    label_column: R::Column,
    search_columns: Vec<R::Column>,
    columns: Table<R::Column>,
    record_path: Option<String>,
    allow_attach: bool,
    _parent: std::marker::PhantomData<E>,
}

impl<E, R> HasMany<E, R>
where
    E: EntityTrait,
    R: EntityTrait,
{
    /// Declare a has-many relation.
    ///
    /// - `name`: URL segment and template key (e.g. `orders`).
    /// - `label`: human label (e.g. `Orders`).
    /// - `fk`: foreign-key column on `R` referencing the parent.
    /// - `target_pk`: primary-key column of `R`.
    /// - `label_column`: column of `R` shown when choosing records.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        label: impl Into<String>,
        fk: R::Column,
        target_pk: R::Column,
        label_column: R::Column,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            fk,
            target_pk,
            label_column,
            search_columns: Vec::new(),
            columns: Table::new(),
            record_path: None,
            allow_attach: false,
            _parent: std::marker::PhantomData,
        }
    }

    /// Columns shown in the related table.
    #[must_use]
    pub fn columns(mut self, columns: Table<R::Column>) -> Self {
        self.columns = columns;
        self
    }

    /// Columns matched by search (defaults to the label column).
    #[must_use]
    pub fn search(mut self, columns: Vec<R::Column>) -> Self {
        self.search_columns = columns;
        self
    }

    /// Base path of the related resource, for "Open" links
    /// (`{record_path}/{id}`).
    #[must_use]
    pub fn record_path(mut self, path: impl Into<String>) -> Self {
        self.record_path = Some(path.into());
        self
    }

    /// Offer attaching existing related records.
    #[must_use]
    pub fn allow_attach(mut self) -> Self {
        self.allow_attach = true;
        self
    }

    fn search_condition(&self, query: &str) -> Condition {
        let mut search_columns = self.search_columns.iter();
        let mut condition = Condition::any().add(
            search_columns
                .next()
                .unwrap_or(&self.label_column)
                .contains(query),
        );
        for column in search_columns {
            condition = condition.add(column.contains(query));
        }
        condition
    }
}

#[async_trait]
impl<E, R> HasManyOps for HasMany<E, R>
where
    E: EntityTrait + Send + Sync + 'static,
    R: EntityTrait + Send + Sync + 'static,
    R::Model: Send + Sync + IntoActiveModel<R::ActiveModel>,
    R::ActiveModel: ActiveModelBehavior + Send,
{
    fn name(&self) -> &str {
        &self.name
    }

    fn label(&self) -> &str {
        &self.label
    }

    fn fk(&self) -> &str {
        self.fk.as_str()
    }

    fn allow_attach(&self) -> bool {
        self.allow_attach
    }

    fn record_path(&self) -> Option<&str> {
        self.record_path.as_deref()
    }

    fn columns(&self) -> Vec<crate::resource::ColumnView> {
        self.columns
            .columns
            .iter()
            .map(|column| crate::resource::ColumnView {
                key: column.column.as_str().to_string(),
                label: column.label.clone(),
                sortable: false,
                kind: column.kind,
            })
            .collect()
    }

    async fn page(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        page: u64,
        per_page: u64,
        query: &str,
    ) -> AdminResult<RecordPage> {
        let per_page = per_page.clamp(1, crate::resource::MAX_PER_PAGE);
        let mut select = R::find()
            .filter(self.fk.eq(parent))
            .order_by_asc(self.target_pk);

        let query = query.trim();
        if !query.is_empty() {
            select = select.filter(self.search_condition(query));
        }

        let paginator = select.paginate(db, per_page);
        let total = paginator
            .num_items()
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        let total_pages = paginator
            .num_pages()
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        let page = page.clamp(1, total_pages.max(1));
        let models = paginator
            .fetch_page(page - 1)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;

        Ok(RecordPage {
            records: models
                .iter()
                .map(|model| RecordView {
                    id: value_display(&model.get(self.target_pk)),
                    cells: self
                        .columns
                        .columns
                        .iter()
                        .map(|column| crate::resource::Cell {
                            value: value_display(&model.get(column.column)),
                            kind: column.kind,
                        })
                        .collect(),
                    form_values: std::collections::HashMap::new(),
                    form_multi_values: std::collections::HashMap::new(),
                })
                .collect(),
            page,
            total_pages: total_pages.max(1),
            total,
        })
    }

    async fn attach_options(
        &self,
        db: &DatabaseConnection,
        parent: &Value,
        query: &str,
    ) -> AdminResult<Vec<OptionView>> {
        let mut select = R::find()
            .filter(self.fk.ne(parent.clone()))
            .order_by_asc(self.label_column)
            .limit(MAX_OPTIONS);

        let query = query.trim();
        if !query.is_empty() {
            select = select.filter(self.search_condition(query));
        }

        let models = select
            .all(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        Ok(models
            .iter()
            .map(|model| OptionView {
                id: value_display(&model.get(self.target_pk)),
                label: value_display(&model.get(self.label_column)),
            })
            .collect())
    }

    async fn attach(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        related_id: &str,
    ) -> AdminResult<()> {
        let pk = value_from_input(self.target_pk.def().get_column_type(), related_id)
            .map_err(|msg| AdminError::Validation(format!("invalid id: {msg}")))?;
        let model = R::find()
            .filter(self.target_pk.eq(pk))
            .one(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?
            .ok_or(AdminError::NotFound)?;
        let mut active = model.into_active_model();
        active.set(self.fk, parent);
        active
            .update(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        Ok(())
    }
}

/// Static description of a has-one relation, used to render its card.
#[derive(Debug, Clone, Serialize)]
pub struct HasOneConfigView {
    /// Relation name (URL segment).
    pub name: String,
    /// Human-readable label.
    pub label: String,
    /// Foreign-key column on the related entity.
    pub fk: String,
    /// Optional base path of the related resource (enables "Open" links).
    pub record_path: Option<String>,
    /// Columns shown on the related-record card.
    pub columns: Vec<crate::resource::ColumnView>,
}

/// Type-erased has-one relation manager.
#[async_trait]
pub trait HasOneOps: Send + Sync {
    /// Relation name.
    fn name(&self) -> &str;
    /// Human-readable label.
    fn label(&self) -> &str;
    /// Foreign-key column name on the related entity.
    fn fk(&self) -> &str;
    /// Optional base path of the related resource.
    fn record_path(&self) -> Option<&str>;
    /// Whether `principal` may view/edit the related record. Defaults to any
    /// authenticated principal.
    fn can_select(&self, _principal: &UserClaims) -> bool {
        true
    }
    /// Columns shown on the card.
    fn columns(&self) -> Vec<crate::resource::ColumnView>;
    /// Field metadata of the create/edit form.
    fn form_fields(&self) -> Vec<FieldView>;
    /// The record related to `parent`, when present.
    async fn related(
        &self,
        db: &DatabaseConnection,
        parent: Value,
    ) -> AdminResult<Option<RecordView>>;
    /// Create the related record with the foreign key pointing at `parent`.
    async fn create(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        input: &FormInput,
    ) -> AdminResult<FormOutcome>;
    /// Update the related record `id` when it still belongs to `parent`.
    async fn update(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        id: &str,
        input: &FormInput,
    ) -> AdminResult<FormOutcome>;
}

/// A one-to-one relation declared on a resource.
pub struct HasOne<E, R>
where
    E: EntityTrait,
    R: EntityTrait,
{
    name: String,
    label: String,
    fk: R::Column,
    target_pk: R::Column,
    columns: Table<R::Column>,
    form: Form<R::Column>,
    record_path: Option<String>,
    policy: Box<dyn Policy>,
    _parent: std::marker::PhantomData<E>,
}

impl<E, R> HasOne<E, R>
where
    E: EntityTrait,
    R: EntityTrait,
{
    /// Declare a has-one relation.
    ///
    /// - `name`: URL segment and template key (e.g. `profile`).
    /// - `label`: human label (e.g. `Profile`).
    /// - `fk`: foreign-key column on `R` referencing the parent.
    /// - `target_pk`: primary-key column of `R`.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        label: impl Into<String>,
        fk: R::Column,
        target_pk: R::Column,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            fk,
            target_pk,
            columns: Table::new(),
            form: Form::new(),
            record_path: None,
            policy: Box::new(AllowAuthenticated),
            _parent: std::marker::PhantomData,
        }
    }

    /// Columns shown on the related-record card.
    #[must_use]
    pub fn columns(mut self, columns: Table<R::Column>) -> Self {
        self.columns = columns;
        self
    }

    /// Fields of the create/edit form.
    ///
    /// # Panics
    ///
    /// Panics at startup when a declaration cannot be honored, such as a
    /// multi-select field on a non-JSON column.
    #[must_use]
    pub fn form(mut self, form: Form<R::Column>) -> Self {
        form.validate();
        self.form = form;
        self
    }

    /// Base path of the related resource, for "Open" links
    /// (`{record_path}/{id}`).
    #[must_use]
    pub fn record_path(mut self, path: impl Into<String>) -> Self {
        self.record_path = Some(path.into());
        self
    }

    /// Install an authorization policy for viewing/editing the related
    /// record.
    #[must_use]
    pub fn policy(mut self, policy: impl Policy + 'static) -> Self {
        self.policy = Box::new(policy);
        self
    }

    fn record_view(&self, model: &R::Model) -> RecordView {
        let mut form_values = std::collections::HashMap::new();
        let mut form_multi_values = std::collections::HashMap::new();
        for field in self.form.fields() {
            let name = field.column.as_str().to_string();
            if field.kind == crate::resource::FieldKind::MultiSelect {
                form_multi_values.insert(
                    name,
                    crate::resource::sea_orm_resource::json_array_strings(&model.get(field.column)),
                );
            } else {
                form_values.insert(name, value_display(&model.get(field.column)));
            }
        }
        RecordView {
            id: value_display(&model.get(self.target_pk)),
            cells: self
                .columns
                .columns
                .iter()
                .map(|column| crate::resource::Cell {
                    value: value_display(&model.get(column.column)),
                    kind: column.kind,
                })
                .collect(),
            form_values,
            form_multi_values,
        }
    }
}

#[async_trait]
impl<E, R> HasOneOps for HasOne<E, R>
where
    E: EntityTrait + Send + Sync + 'static,
    R: EntityTrait + Send + Sync + 'static,
    R::Model: Send + Sync + IntoActiveModel<R::ActiveModel>,
    R::ActiveModel: ActiveModelBehavior + Send,
{
    fn name(&self) -> &str {
        &self.name
    }

    fn label(&self) -> &str {
        &self.label
    }

    fn fk(&self) -> &str {
        self.fk.as_str()
    }

    fn record_path(&self) -> Option<&str> {
        self.record_path.as_deref()
    }

    fn can_select(&self, principal: &UserClaims) -> bool {
        self.policy.can(principal, Action::View)
    }

    fn columns(&self) -> Vec<crate::resource::ColumnView> {
        self.columns
            .columns
            .iter()
            .map(|column| crate::resource::ColumnView {
                key: column.column.as_str().to_string(),
                label: column.label.clone(),
                sortable: false,
                kind: column.kind,
            })
            .collect()
    }

    fn form_fields(&self) -> Vec<FieldView> {
        self.form.fields().map(|field| field.view()).collect()
    }

    async fn related(
        &self,
        db: &DatabaseConnection,
        parent: Value,
    ) -> AdminResult<Option<RecordView>> {
        let model = R::find()
            .filter(self.fk.eq(parent))
            .order_by_asc(self.target_pk)
            .one(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        Ok(model.as_ref().map(|model| self.record_view(model)))
    }

    async fn create(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        input: &FormInput,
    ) -> AdminResult<FormOutcome> {
        let mut active = R::ActiveModel::default();
        active.set(self.fk, parent);

        let mut errors: Vec<FieldError> = Vec::new();
        apply_form_fields::<R>(&self.form, input, &mut active, &mut errors)?;
        if !errors.is_empty() {
            return Ok(FormOutcome::Invalid(errors));
        }

        let model = active
            .insert(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        Ok(FormOutcome::Created(value_display(
            &model.get(self.target_pk),
        )))
    }

    async fn update(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        id: &str,
        input: &FormInput,
    ) -> AdminResult<FormOutcome> {
        let pk = value_from_input(self.target_pk.def().get_column_type(), id)
            .map_err(|msg| AdminError::Validation(format!("invalid id: {msg}")))?;
        // Scope the record to the parent: a has-one record can only be edited
        // through the parent it belongs to.
        let _existing = R::find()
            .filter(self.target_pk.eq(pk.clone()))
            .filter(self.fk.eq(parent))
            .one(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?
            .ok_or(AdminError::NotFound)?;

        let mut active = R::ActiveModel::default();
        active.set(self.target_pk, pk);

        let mut errors: Vec<FieldError> = Vec::new();
        apply_form_fields::<R>(&self.form, input, &mut active, &mut errors)?;
        if !errors.is_empty() {
            return Ok(FormOutcome::Invalid(errors));
        }

        active
            .update(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        Ok(FormOutcome::Updated)
    }
}

/// Static description of a many-to-many relation, used to render its section.
#[derive(Debug, Clone, Serialize)]
pub struct BelongsToManyConfigView {
    /// Relation name (URL segment).
    pub name: String,
    /// Human-readable label.
    pub label: String,
    /// Parent foreign-key column on the pivot entity.
    pub fk: String,
    /// Related foreign-key column on the pivot entity.
    pub related_fk: String,
    /// Whether attaching existing records is offered.
    pub allow_attach: bool,
    /// Optional base path of the related resource (enables "Open" links).
    pub record_path: Option<String>,
    /// Columns shown in the related table.
    pub columns: Vec<crate::resource::ColumnView>,
}

/// Type-erased many-to-many relation manager.
#[async_trait]
pub trait BelongsToManyOps: Send + Sync {
    /// Relation name.
    fn name(&self) -> &str;
    /// Human-readable label.
    fn label(&self) -> &str;
    /// Parent foreign-key column name on the pivot entity.
    fn fk(&self) -> &str;
    /// Related foreign-key column name on the pivot entity.
    fn related_fk(&self) -> &str;
    /// Whether attaching existing records is offered.
    fn allow_attach(&self) -> bool;
    /// Whether `principal` may view/attach/detach related records. Defaults to
    /// any authenticated principal.
    fn can_select(&self, _principal: &UserClaims) -> bool {
        true
    }
    /// Optional base path of the related resource.
    fn record_path(&self) -> Option<&str>;
    /// Columns shown in the related table.
    fn columns(&self) -> Vec<crate::resource::ColumnView>;
    /// One page of related records for `parent`.
    async fn page(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        page: u64,
        per_page: u64,
        query: &str,
    ) -> AdminResult<RecordPage>;
    /// Search attachable records (not yet linked to `parent`).
    async fn attach_options(
        &self,
        db: &DatabaseConnection,
        parent: &Value,
        query: &str,
    ) -> AdminResult<Vec<OptionView>>;
    /// Link `related_id` to `parent` through the pivot entity.
    async fn attach(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        related_id: &str,
    ) -> AdminResult<()>;
    /// Remove the pivot row linking `related_id` to `parent`.
    async fn detach(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        related_id: &str,
    ) -> AdminResult<()>;
}

/// A many-to-many relation declared on a resource, backed by a pivot entity.
pub struct BelongsToMany<E, R, P>
where
    E: EntityTrait,
    R: EntityTrait,
    P: EntityTrait,
{
    name: String,
    label: String,
    parent_fk: P::Column,
    related_fk: P::Column,
    target_pk: R::Column,
    label_column: R::Column,
    search_columns: Vec<R::Column>,
    columns: Table<R::Column>,
    record_path: Option<String>,
    allow_attach: bool,
    policy: Box<dyn Policy>,
    _parent: std::marker::PhantomData<E>,
}

impl<E, R, P> BelongsToMany<E, R, P>
where
    E: EntityTrait,
    R: EntityTrait,
    P: EntityTrait,
{
    /// Declare a many-to-many relation.
    ///
    /// - `name`: URL segment and template key (e.g. `tags`).
    /// - `label`: human label (e.g. `Tags`).
    /// - `parent_fk`: pivot column referencing the parent.
    /// - `related_fk`: pivot column referencing the related record.
    /// - `target_pk`: primary-key column of `R`.
    /// - `label_column`: column of `R` shown when choosing records.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        label: impl Into<String>,
        parent_fk: P::Column,
        related_fk: P::Column,
        target_pk: R::Column,
        label_column: R::Column,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            parent_fk,
            related_fk,
            target_pk,
            label_column,
            search_columns: Vec::new(),
            columns: Table::new(),
            record_path: None,
            allow_attach: false,
            policy: Box::new(AllowAuthenticated),
            _parent: std::marker::PhantomData,
        }
    }

    /// Columns shown in the related table.
    #[must_use]
    pub fn columns(mut self, columns: Table<R::Column>) -> Self {
        self.columns = columns;
        self
    }

    /// Columns matched by search (defaults to the label column).
    #[must_use]
    pub fn search(mut self, columns: Vec<R::Column>) -> Self {
        self.search_columns = columns;
        self
    }

    /// Base path of the related resource, for "Open" links
    /// (`{record_path}/{id}`).
    #[must_use]
    pub fn record_path(mut self, path: impl Into<String>) -> Self {
        self.record_path = Some(path.into());
        self
    }

    /// Offer attaching existing related records.
    #[must_use]
    pub fn allow_attach(mut self) -> Self {
        self.allow_attach = true;
        self
    }

    /// Install an authorization policy for the related records.
    #[must_use]
    pub fn policy(mut self, policy: impl Policy + 'static) -> Self {
        self.policy = Box::new(policy);
        self
    }

    fn search_condition(&self, query: &str) -> Condition {
        let mut search_columns = self.search_columns.iter();
        let mut condition = Condition::any().add(
            search_columns
                .next()
                .unwrap_or(&self.label_column)
                .contains(query),
        );
        for column in search_columns {
            condition = condition.add(column.contains(query));
        }
        condition
    }

    /// Subquery selecting the related ids linked to `parent`.
    fn linked_ids(&self, parent: &Value) -> sea_orm::sea_query::SelectStatement {
        P::find()
            .select_only()
            .column(self.related_fk)
            .filter(self.parent_fk.eq(parent.clone()))
            .into_query()
    }
}

#[async_trait]
impl<E, R, P> BelongsToManyOps for BelongsToMany<E, R, P>
where
    E: EntityTrait + Send + Sync + 'static,
    R: EntityTrait + Send + Sync + 'static,
    R::Model: Send + Sync,
    P: EntityTrait + Send + Sync + 'static,
    P::Model: Send + Sync + IntoActiveModel<P::ActiveModel>,
    P::ActiveModel: ActiveModelBehavior + Send,
{
    fn name(&self) -> &str {
        &self.name
    }

    fn label(&self) -> &str {
        &self.label
    }

    fn fk(&self) -> &str {
        self.parent_fk.as_str()
    }

    fn related_fk(&self) -> &str {
        self.related_fk.as_str()
    }

    fn allow_attach(&self) -> bool {
        self.allow_attach
    }

    fn can_select(&self, principal: &UserClaims) -> bool {
        self.policy.can(principal, Action::View)
    }

    fn record_path(&self) -> Option<&str> {
        self.record_path.as_deref()
    }

    fn columns(&self) -> Vec<crate::resource::ColumnView> {
        self.columns
            .columns
            .iter()
            .map(|column| crate::resource::ColumnView {
                key: column.column.as_str().to_string(),
                label: column.label.clone(),
                sortable: false,
                kind: column.kind,
            })
            .collect()
    }

    async fn page(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        page: u64,
        per_page: u64,
        query: &str,
    ) -> AdminResult<RecordPage> {
        let per_page = per_page.clamp(1, crate::resource::MAX_PER_PAGE);
        let mut select = R::find()
            .filter(self.target_pk.in_subquery(self.linked_ids(&parent)))
            .order_by_asc(self.target_pk);

        let query = query.trim();
        if !query.is_empty() {
            select = select.filter(self.search_condition(query));
        }

        let paginator = select.paginate(db, per_page);
        let total = paginator
            .num_items()
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        let total_pages = paginator
            .num_pages()
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        let page = page.clamp(1, total_pages.max(1));
        let models = paginator
            .fetch_page(page - 1)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;

        Ok(RecordPage {
            records: models
                .iter()
                .map(|model| RecordView {
                    id: value_display(&model.get(self.target_pk)),
                    cells: self
                        .columns
                        .columns
                        .iter()
                        .map(|column| crate::resource::Cell {
                            value: value_display(&model.get(column.column)),
                            kind: column.kind,
                        })
                        .collect(),
                    form_values: std::collections::HashMap::new(),
                    form_multi_values: std::collections::HashMap::new(),
                })
                .collect(),
            page,
            total_pages: total_pages.max(1),
            total,
        })
    }

    async fn attach_options(
        &self,
        db: &DatabaseConnection,
        parent: &Value,
        query: &str,
    ) -> AdminResult<Vec<OptionView>> {
        let mut select = R::find()
            .filter(self.target_pk.not_in_subquery(self.linked_ids(parent)))
            .order_by_asc(self.label_column)
            .limit(MAX_OPTIONS);

        let query = query.trim();
        if !query.is_empty() {
            select = select.filter(self.search_condition(query));
        }

        let models = select
            .all(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        Ok(models
            .iter()
            .map(|model| OptionView {
                id: value_display(&model.get(self.target_pk)),
                label: value_display(&model.get(self.label_column)),
            })
            .collect())
    }

    async fn attach(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        related_id: &str,
    ) -> AdminResult<()> {
        let pk = value_from_input(self.target_pk.def().get_column_type(), related_id)
            .map_err(|msg| AdminError::Validation(format!("invalid id: {msg}")))?;
        R::find()
            .filter(self.target_pk.eq(pk.clone()))
            .one(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?
            .ok_or(AdminError::NotFound)?;

        // Idempotent: attaching an already-linked record changes nothing.
        let linked = P::find()
            .filter(self.parent_fk.eq(parent.clone()))
            .filter(self.related_fk.eq(pk.clone()))
            .count(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        if linked > 0 {
            return Ok(());
        }

        let mut active = P::ActiveModel::default();
        active.set(self.parent_fk, parent);
        active.set(self.related_fk, pk);
        active
            .insert(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        Ok(())
    }

    async fn detach(
        &self,
        db: &DatabaseConnection,
        parent: Value,
        related_id: &str,
    ) -> AdminResult<()> {
        let pk = value_from_input(self.target_pk.def().get_column_type(), related_id)
            .map_err(|msg| AdminError::Validation(format!("invalid id: {msg}")))?;
        P::delete_many()
            .filter(self.parent_fk.eq(parent))
            .filter(self.related_fk.eq(pk))
            .exec(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;
        Ok(())
    }
}
