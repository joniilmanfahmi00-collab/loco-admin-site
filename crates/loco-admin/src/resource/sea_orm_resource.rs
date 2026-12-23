//! Generic SeaORM-backed resource.
//!
//! `SeaOrmResource<E>` implements [`ResourceOps`] for any SeaORM entity `E`.
//! Columns and form fields are declared explicitly with the entity's own
//! `Column` enum, so there is no schema introspection and no mass assignment:
//! only declared columns are read from or written to the database.

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use loco_rs::auth::jwt::UserClaims;
use loco_rs::prelude::*;
use sea_orm::sea_query::{Expr, ExprTrait, Func, LikeExpr};
use sea_orm::{ColumnType, IdenStatic, QuerySelect, TransactionTrait, Value};

use crate::error::{AdminError, AdminResult};
use crate::resource::{
    form::{FieldKind, Form},
    relation::{
        BelongsTo, BelongsToMany, BelongsToManyConfigView, BelongsToManyOps, HasMany,
        HasManyConfigView, HasManyOps, HasOne, HasOneConfigView, HasOneOps, RelationConfigView,
        RelationOps,
    },
    table::Table,
    Action, AllowAuthenticated, Cell, ColumnView, FieldError, FieldView, FormInput, FormOutcome,
    OptionView, Policy, RecordPage, RecordView, ResourceOps,
};

/// Default page size for resource lists.
pub const DEFAULT_PER_PAGE: u64 = 25;
/// Hard cap on page size, enforced server-side.
pub const MAX_PER_PAGE: u64 = 100;

/// Escape character declared in search `LIKE` expressions.
const LIKE_ESCAPE: char = '\\';

/// Rows fetched per keyset batch during CSV export.
const EXPORT_BATCH: u64 = 500;

/// Escape `LIKE` wildcards so user input matches literally.
fn escape_like(value: &str) -> String {
    value
        .replace(LIKE_ESCAPE, "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

/// A resource backed by one SeaORM entity.
pub struct SeaOrmResource<E>
where
    E: EntityTrait,
{
    slug: String,
    label: String,
    primary_key: E::Column,
    table: Table<E::Column>,
    form: Form<E::Column>,
    search_columns: Vec<E::Column>,
    per_page: u64,
    policy: Box<dyn Policy>,
    relations: Vec<Arc<dyn RelationOps>>,
    has_many: Vec<Arc<dyn HasManyOps>>,
    has_one: Vec<Arc<dyn HasOneOps>>,
    belongs_to_many: Vec<Arc<dyn BelongsToManyOps>>,
}

impl<E> SeaOrmResource<E>
where
    E: EntityTrait,
{
    /// Create a resource for entity `E`.
    ///
    /// `primary_key` names the column used in URLs and lookups (for example a
    /// `pid` UUID column rather than the numeric `id`).
    #[must_use]
    pub fn new(slug: impl Into<String>, label: impl Into<String>, primary_key: E::Column) -> Self {
        Self {
            slug: slug.into(),
            label: label.into(),
            primary_key,
            table: Table::new(),
            form: Form::new(),
            search_columns: Vec::new(),
            per_page: DEFAULT_PER_PAGE,
            policy: Box::new(AllowAuthenticated),
            relations: Vec::new(),
            has_many: Vec::new(),
            has_one: Vec::new(),
            belongs_to_many: Vec::new(),
        }
    }

    /// Declare the table columns.
    #[must_use]
    pub fn table(mut self, table: Table<E::Column>) -> Self {
        self.table = table;
        self
    }

    /// Declare the form fields.
    ///
    /// # Panics
    ///
    /// Panics at startup when a declaration cannot be honored, such as a
    /// multi-select field on a non-JSON column.
    #[must_use]
    pub fn form(mut self, form: Form<E::Column>) -> Self {
        form.validate();
        self.form = form;
        self
    }

    /// Declare the columns the list search matches against (substring
    /// match). Search stays off until at least one column is declared, so
    /// no query ever scans undeclared columns.
    #[must_use]
    pub fn search(mut self, columns: Vec<E::Column>) -> Self {
        self.search_columns = columns;
        self
    }

    /// Set the page size (clamped to `1..=MAX_PER_PAGE`).
    #[must_use]
    pub fn per_page(mut self, per_page: u64) -> Self {
        self.per_page = per_page.clamp(1, MAX_PER_PAGE);
        self
    }

    /// Install an authorization policy.
    #[must_use]
    pub fn policy(mut self, policy: impl Policy + 'static) -> Self {
        self.policy = Box::new(policy);
        self
    }

    /// Declare a belongs-to relation (Priority 1 relation manager).
    #[must_use]
    pub fn belongs_to<R>(mut self, relation: BelongsTo<E, R>) -> Self
    where
        E: Send + Sync + 'static,
        R: EntityTrait + Send + Sync + 'static,
        R::Model: Send + Sync,
    {
        self.relations.push(Arc::new(relation));
        self
    }

    /// Look up a declared relation by name.
    fn relation(&self, name: &str) -> AdminResult<&Arc<dyn RelationOps>> {
        self.relations
            .iter()
            .find(|relation| relation.name() == name)
            .ok_or(AdminError::NotFound)
    }

    /// Declare a has-many relation (Priority 2 relation manager).
    #[must_use]
    pub fn has_many<R>(mut self, relation: HasMany<E, R>) -> Self
    where
        E: Send + Sync + 'static,
        R: EntityTrait + Send + Sync + 'static,
        R::Model: Send + Sync + IntoActiveModel<R::ActiveModel>,
        R::ActiveModel: ActiveModelBehavior + Send,
    {
        self.has_many.push(Arc::new(relation));
        self
    }

    /// Declare a has-one relation (Priority 3 relation manager).
    #[must_use]
    pub fn has_one<R>(mut self, relation: HasOne<E, R>) -> Self
    where
        E: Send + Sync + 'static,
        R: EntityTrait + Send + Sync + 'static,
        R::Model: Send + Sync + IntoActiveModel<R::ActiveModel>,
        R::ActiveModel: ActiveModelBehavior + Send,
    {
        self.has_one.push(Arc::new(relation));
        self
    }

    /// Look up a declared has-one relation by name.
    fn has_one_relation(&self, name: &str) -> AdminResult<&Arc<dyn HasOneOps>> {
        self.has_one
            .iter()
            .find(|relation| relation.name() == name)
            .ok_or(AdminError::NotFound)
    }

    /// Declare a many-to-many relation (Priority 4 relation manager).
    #[must_use]
    pub fn belongs_to_many<R, P>(mut self, relation: BelongsToMany<E, R, P>) -> Self
    where
        E: Send + Sync + 'static,
        R: EntityTrait + Send + Sync + 'static,
        R::Model: Send + Sync,
        P: EntityTrait + Send + Sync + 'static,
        P::Model: Send + Sync + IntoActiveModel<P::ActiveModel>,
        P::ActiveModel: ActiveModelBehavior + Send,
    {
        self.belongs_to_many.push(Arc::new(relation));
        self
    }

    /// Find a many-to-many relation by name.
    fn many_to_many_relation(&self, name: &str) -> Option<&Arc<dyn BelongsToManyOps>> {
        self.belongs_to_many
            .iter()
            .find(|relation| relation.name() == name)
    }

    /// The primary-key column.
    #[must_use]
    pub fn primary_key(&self) -> E::Column {
        self.primary_key
    }

    /// Parse a primary-key string from the URL into a SeaORM [`Value`].
    fn pk_value(&self, id: &str) -> AdminResult<Value> {
        value_from_input(self.primary_key.def().get_column_type(), id)
            .map_err(|msg| AdminError::Validation(format!("invalid id: {msg}")))
    }

    /// Render one model as a table row plus form values.
    fn record_view(&self, model: &E::Model) -> RecordView {
        let cells = self
            .table
            .columns
            .iter()
            .map(|c| Cell {
                value: value_display(&model.get(c.column)),
                kind: c.kind,
            })
            .collect();

        let mut form_values = HashMap::new();
        let mut form_multi_values = HashMap::new();
        for field in self.form.fields() {
            let name = field.column.as_str().to_string();
            if field.kind == crate::resource::FieldKind::MultiSelect {
                form_multi_values.insert(name, json_array_strings(&model.get(field.column)));
            } else {
                form_values.insert(name, value_display(&model.get(field.column)));
            }
        }
        for relation in &self.relations {
            if let Ok(column) = E::Column::from_str(relation.fk()) {
                form_values.insert(relation.fk().to_string(), value_display(&model.get(column)));
            }
        }

        RecordView {
            id: value_display(&model.get(self.primary_key)),
            cells,
            form_values,
            form_multi_values,
        }
    }
}

#[async_trait]
impl<E> ResourceOps for SeaOrmResource<E>
where
    E: EntityTrait,
    E::Model: Send + Sync + IntoActiveModel<E::ActiveModel>,
    E::ActiveModel: ActiveModelBehavior + Send,
{
    fn slug(&self) -> &str {
        &self.slug
    }

    fn label(&self) -> &str {
        &self.label
    }

    fn per_page(&self) -> u64 {
        self.per_page
    }

    fn table_columns(&self) -> Vec<ColumnView> {
        self.table
            .columns
            .iter()
            .map(|c| ColumnView {
                key: c.column.as_str().to_string(),
                label: c.label.clone(),
                sortable: c.sortable,
                kind: c.kind,
            })
            .collect()
    }

    fn searchable(&self) -> bool {
        !self.search_columns.is_empty()
    }

    fn form_fields(&self) -> Vec<FieldView> {
        self.form.fields().map(|f| f.view()).collect()
    }

    fn form_sections(&self) -> Vec<crate::resource::FormSectionMeta> {
        self.form
            .sections
            .iter()
            .map(|section| crate::resource::FormSectionMeta {
                title: section.title.clone(),
                description: section.description.clone(),
                field_names: section
                    .fields
                    .iter()
                    .map(|field| field.column.as_str().to_string())
                    .collect(),
            })
            .collect()
    }

    fn can(&self, principal: &UserClaims, action: Action) -> bool {
        self.policy.can(principal, action)
    }

    async fn list(
        &self,
        db: &DatabaseConnection,
        query: &crate::resource::ListQuery,
    ) -> AdminResult<RecordPage> {
        let per_page = query.per_page.clamp(1, MAX_PER_PAGE);
        let mut select = E::find();

        // Search: substring match over the explicitly declared columns.
        // LOWER() on both sides keeps it case-insensitive on PostgreSQL (and
        // is harmless on SQLite/MySQL, whose LIKE is already insensitive) and
        // the wildcards in the user's text are escaped so they match literally.
        let search = query.search.trim();
        if !search.is_empty() && !self.search_columns.is_empty() {
            let pattern = format!("%{}%", escape_like(&search.to_lowercase()));
            let mut condition = sea_orm::Condition::any();
            for column in &self.search_columns {
                let lowered = Expr::expr(Func::lower(Expr::col(column.as_column_ref())));
                condition =
                    condition.add(lowered.like(LikeExpr::new(pattern.clone()).escape(LIKE_ESCAPE)));
            }
            select = select.filter(condition);
        }

        // Sorting: the browser-supplied key is honored only when it names
        // a column declared sortable; anything else falls back to the
        // stable primary-key order. The primary key is the tiebreaker.
        let sort_column = query.sort.as_deref().and_then(|key| {
            self.table
                .columns
                .iter()
                .find(|c| c.sortable && c.column.as_str() == key)
                .map(|c| c.column)
        });
        select = match sort_column {
            Some(column) if query.descending => select.order_by_desc(column),
            Some(column) => select.order_by_asc(column),
            None => select,
        };
        let select = select.order_by_asc(self.primary_key);

        let paginator = select.paginate(db, per_page);
        // One query for both numbers instead of COUNT + COUNT-for-pages.
        let counts = paginator.num_items_and_pages().await.map_err(db_error)?;
        let total = counts.number_of_items;
        let total_pages = counts.number_of_pages;
        let page = query.page.clamp(1, Ord::max(total_pages, 1));
        let models = paginator.fetch_page(page - 1).await.map_err(db_error)?;

        Ok(RecordPage {
            records: models.iter().map(|m| self.record_view(m)).collect(),
            page,
            total_pages: Ord::max(total_pages, 1),
            total,
        })
    }

    async fn find(&self, db: &DatabaseConnection, id: &str) -> AdminResult<Option<RecordView>> {
        let pk = self.pk_value(id)?;
        let model = E::find()
            .filter(self.primary_key.eq(pk))
            .one(db)
            .await
            .map_err(db_error)?;
        Ok(model.as_ref().map(|m| self.record_view(m)))
    }

    async fn create(&self, db: &DatabaseConnection, input: &FormInput) -> AdminResult<FormOutcome> {
        let mut active = E::ActiveModel::default();
        let mut errors = Vec::new();

        apply_form_fields::<E>(&self.form, input, &mut active, &mut errors)?;

        apply_relations(&mut active, &self.relations, input, true, &mut errors);

        if !errors.is_empty() {
            return Ok(FormOutcome::Invalid(errors));
        }

        let model = active.insert(db).await.map_err(db_error)?;
        Ok(FormOutcome::Created(value_display(
            &model.get(self.primary_key),
        )))
    }

    async fn update(
        &self,
        db: &DatabaseConnection,
        id: &str,
        input: &FormInput,
    ) -> AdminResult<FormOutcome> {
        let pk = self.pk_value(id)?;
        let existing = E::find()
            .filter(self.primary_key.eq(pk.clone()))
            .one(db)
            .await
            .map_err(db_error)?
            .ok_or(AdminError::NotFound)?;

        let mut active = E::ActiveModel::default();
        active.set(self.primary_key, pk);
        let mut errors = Vec::new();

        apply_form_fields::<E>(&self.form, input, &mut active, &mut errors)?;

        // Reject no-op updates early: the record must exist within scope.
        let _ = existing;

        apply_relations(&mut active, &self.relations, input, false, &mut errors);

        if !errors.is_empty() {
            return Ok(FormOutcome::Invalid(errors));
        }

        active.update(db).await.map_err(db_error)?;
        Ok(FormOutcome::Updated)
    }

    async fn delete(&self, db: &DatabaseConnection, id: &str) -> AdminResult<()> {
        let pk = self.pk_value(id)?;
        let model = E::find()
            .filter(self.primary_key.eq(pk))
            .one(db)
            .await
            .map_err(db_error)?
            .ok_or(AdminError::NotFound)?;
        model.delete(db).await.map_err(db_error)?;
        Ok(())
    }

    async fn delete_many(&self, db: &DatabaseConnection, ids: &[String]) -> AdminResult<()> {
        // One transaction for the whole batch: a failing id rolls back the
        // records already deleted instead of leaving a partial delete.
        let txn = db.begin().await.map_err(db_error)?;
        for id in ids {
            let pk = self.pk_value(id)?;
            let model = E::find()
                .filter(self.primary_key.eq(pk))
                .one(&txn)
                .await
                .map_err(db_error)?
                .ok_or(AdminError::NotFound)?;
            model.delete(&txn).await.map_err(db_error)?;
        }
        txn.commit().await.map_err(db_error)?;
        Ok(())
    }

    async fn export_rows(
        &self,
        db: &DatabaseConnection,
        limit: u64,
    ) -> AdminResult<Vec<RecordView>> {
        // Keyset batches on the primary key: no COUNT and no OFFSET, so the
        // cost stays flat over the table instead of growing per page.
        let mut rows = Vec::new();
        let mut after: Option<Value> = None;
        while (rows.len() as u64) < limit {
            let take = Ord::min(limit - rows.len() as u64, EXPORT_BATCH);
            let mut select = E::find();
            if let Some(after) = &after {
                select = select.filter(self.primary_key.gt(after.clone()));
            }
            let models = select
                .order_by_asc(self.primary_key)
                .limit(take)
                .all(db)
                .await
                .map_err(db_error)?;
            let fetched = models.len() as u64;
            if let Some(last) = models.last() {
                after = Some(last.get(self.primary_key));
            }
            rows.extend(models.iter().map(|model| self.record_view(model)));
            if fetched < take {
                break;
            }
        }
        Ok(rows)
    }

    fn relations(&self) -> Vec<RelationConfigView> {
        self.relations
            .iter()
            .map(|relation| RelationConfigView {
                name: relation.name().to_string(),
                label: relation.label().to_string(),
                fk: relation.fk().to_string(),
                nullable: relation.nullable(),
            })
            .collect()
    }

    async fn relation_options(
        &self,
        db: &DatabaseConnection,
        name: &str,
        query: &str,
    ) -> AdminResult<Vec<OptionView>> {
        self.relation(name)?.options(db, query).await
    }

    async fn relation_preview(
        &self,
        db: &DatabaseConnection,
        name: &str,
        id: &str,
    ) -> AdminResult<Option<OptionView>> {
        self.relation(name)?.preview(db, id).await
    }

    fn can_select_relation(&self, principal: &UserClaims, name: &str) -> bool {
        if let Some(relation) = self
            .relations
            .iter()
            .find(|relation| relation.name() == name)
        {
            return relation.can_select(principal);
        }
        if let Some(relation) = self
            .has_many
            .iter()
            .find(|relation| relation.name() == name)
        {
            return relation.can_select(principal);
        }
        if let Some(relation) = self.has_one.iter().find(|relation| relation.name() == name) {
            return relation.can_select(principal);
        }
        if let Some(relation) = self.many_to_many_relation(name) {
            return relation.can_select(principal);
        }
        false
    }

    fn has_many_relations(&self) -> Vec<HasManyConfigView> {
        self.has_many
            .iter()
            .map(|relation| HasManyConfigView {
                name: relation.name().to_string(),
                label: relation.label().to_string(),
                fk: relation.fk().to_string(),
                allow_attach: relation.allow_attach(),
                record_path: relation.record_path().map(str::to_string),
                columns: relation.columns(),
            })
            .collect()
    }

    async fn related_page(
        &self,
        db: &DatabaseConnection,
        parent_id: &str,
        name: &str,
        page: u64,
        per_page: u64,
        query: &str,
    ) -> AdminResult<RecordPage> {
        let pk = self.pk_value(parent_id)?;
        if let Some(relation) = self
            .has_many
            .iter()
            .find(|relation| relation.name() == name)
        {
            return relation.page(db, pk, page, per_page, query).await;
        }
        if let Some(relation) = self.many_to_many_relation(name) {
            return relation.page(db, pk, page, per_page, query).await;
        }
        Err(AdminError::NotFound)
    }

    async fn attach_options(
        &self,
        db: &DatabaseConnection,
        parent_id: &str,
        name: &str,
        query: &str,
    ) -> AdminResult<Vec<OptionView>> {
        let pk = self.pk_value(parent_id)?;
        if let Some(relation) = self
            .has_many
            .iter()
            .find(|relation| relation.name() == name)
        {
            return relation.attach_options(db, &pk, query).await;
        }
        if let Some(relation) = self.many_to_many_relation(name) {
            return relation.attach_options(db, &pk, query).await;
        }
        Err(AdminError::NotFound)
    }

    async fn attach_related(
        &self,
        db: &DatabaseConnection,
        parent_id: &str,
        name: &str,
        related_id: &str,
    ) -> AdminResult<()> {
        let pk = self.pk_value(parent_id)?;
        if let Some(relation) = self
            .has_many
            .iter()
            .find(|relation| relation.name() == name)
        {
            return relation.attach(db, pk, related_id).await;
        }
        if let Some(relation) = self.many_to_many_relation(name) {
            return relation.attach(db, pk, related_id).await;
        }
        Err(AdminError::NotFound)
    }

    async fn detach_related(
        &self,
        db: &DatabaseConnection,
        parent_id: &str,
        name: &str,
        related_id: &str,
    ) -> AdminResult<()> {
        let pk = self.pk_value(parent_id)?;
        self.many_to_many_relation(name)
            .ok_or(AdminError::NotFound)?
            .detach(db, pk, related_id)
            .await
    }

    fn belongs_to_many_relations(&self) -> Vec<BelongsToManyConfigView> {
        self.belongs_to_many
            .iter()
            .map(|relation| BelongsToManyConfigView {
                name: relation.name().to_string(),
                label: relation.label().to_string(),
                fk: relation.fk().to_string(),
                related_fk: relation.related_fk().to_string(),
                allow_attach: relation.allow_attach(),
                record_path: relation.record_path().map(str::to_string),
                columns: relation.columns(),
            })
            .collect()
    }

    fn has_one_relations(&self) -> Vec<HasOneConfigView> {
        self.has_one
            .iter()
            .map(|relation| HasOneConfigView {
                name: relation.name().to_string(),
                label: relation.label().to_string(),
                fk: relation.fk().to_string(),
                record_path: relation.record_path().map(str::to_string),
                columns: relation.columns(),
            })
            .collect()
    }

    async fn related_one(
        &self,
        db: &DatabaseConnection,
        parent_id: &str,
        name: &str,
    ) -> AdminResult<Option<RecordView>> {
        let pk = self.pk_value(parent_id)?;
        self.has_one_relation(name)?.related(db, pk).await
    }

    fn related_one_fields(&self, name: &str) -> AdminResult<Vec<FieldView>> {
        Ok(self.has_one_relation(name)?.form_fields())
    }

    async fn save_related_one(
        &self,
        db: &DatabaseConnection,
        parent_id: &str,
        name: &str,
        input: &FormInput,
    ) -> AdminResult<FormOutcome> {
        let pk = self.pk_value(parent_id)?;
        let relation = self.has_one_relation(name)?;
        match relation.related(db, pk.clone()).await? {
            Some(record) => relation.update(db, pk, &record.id, input).await,
            None => relation.create(db, pk, input).await,
        }
    }
}

/// Normalize one declared form field into a typed SeaORM value.
pub(crate) fn field_value<C>(column: C, kind: FieldKind, raw: &str) -> AdminResult<Option<Value>>
where
    C: ColumnTrait,
{
    let raw = match kind {
        FieldKind::Checkbox => {
            if matches!(raw, "1" | "true" | "on") {
                "1"
            } else {
                "0"
            }
        }
        _ => raw,
    };
    // A boolean column fed with the normalized checkbox values.
    let col_def = column.def();
    let col_type = col_def.get_column_type();
    let value = if matches!(col_type, ColumnType::Boolean) {
        Value::Bool(Some(matches!(raw, "1" | "true" | "on")))
    } else {
        match value_from_input(col_type, raw) {
            Ok(value) => value,
            Err(msg) => {
                return Err(AdminError::Validation(format!(
                    "{}: {msg}",
                    column.as_str()
                )))
            }
        }
    };
    Ok(Some(value))
}

/// Apply declared form fields from `input` onto `active`, collecting
/// validation errors instead of failing the whole submission.
pub(crate) fn apply_form_fields<E>(
    form: &Form<E::Column>,
    input: &FormInput,
    active: &mut E::ActiveModel,
    errors: &mut Vec<FieldError>,
) -> AdminResult<()>
where
    E: EntityTrait,
{
    for field in form.fields() {
        let name = field.column.as_str().to_string();

        if field.kind == crate::resource::FieldKind::MultiSelect {
            apply_multi_select::<E>(field, input, active, errors);
            continue;
        }
        if field.kind == crate::resource::FieldKind::Repeater {
            apply_repeater::<E>(field, input, active, errors);
            continue;
        }
        if field.kind == crate::resource::FieldKind::RichText {
            apply_rich_text::<E>(field, input, active, errors);
            continue;
        }

        // Repeated keys are ambiguous for a single-value field: reject the
        // submission for that field instead of silently keeping the last.
        let submitted = input.get_all(&name);
        if submitted.len() > 1 {
            errors.push(FieldError {
                field: name,
                message: format!(
                    "{} was submitted {} times; submit one value",
                    field.label,
                    submitted.len()
                ),
            });
            continue;
        }
        let raw = input.get(&name).unwrap_or_default();

        if raw.trim().is_empty() {
            if field.required {
                errors.push(FieldError {
                    field: name,
                    message: format!("{} is required", field.label),
                });
            } else if field.kind == crate::resource::FieldKind::File && input.contains_key(&name) {
                // Explicit clear of an uploaded file (the clear checkbox
                // submits an empty value pair).
                if let Err(err) = active.try_set(field.column, Value::String(None)) {
                    errors.push(FieldError {
                        field: name,
                        message: err.to_string(),
                    });
                }
            }
            continue;
        }

        match field_value(field.column, field.kind, raw) {
            Ok(Some(value)) => {
                if let Err(err) = active.try_set(field.column, value) {
                    errors.push(FieldError {
                        field: name,
                        message: err.to_string(),
                    });
                }
            }
            Ok(None) => {}
            Err(AdminError::Validation(msg)) => errors.push(FieldError {
                field: name,
                message: msg,
            }),
            Err(err) => return Err(err),
        }
    }
    Ok(())
}

/// Apply one multi-select field: values are capped (raw count), de-duplicated
/// keeping the first occurrence, checked against the declared options, and
/// stored as a JSON array. An empty selection clears a nullable column and
/// is a validation error on a required one.
fn apply_multi_select<E>(
    field: &crate::resource::FormField<E::Column>,
    input: &FormInput,
    active: &mut E::ActiveModel,
    errors: &mut Vec<FieldError>,
) where
    E: EntityTrait,
{
    let name = field.column.as_str().to_string();
    let submitted = input.get_all(&name);
    if submitted.len() > crate::resource::MAX_MULTI_VALUES {
        errors.push(FieldError {
            field: name,
            message: format!(
                "{} accepts at most {} values",
                field.label,
                crate::resource::MAX_MULTI_VALUES
            ),
        });
        return;
    }

    let mut values: Vec<&str> = Vec::new();
    for value in submitted {
        if !values.contains(&value) {
            values.push(value);
        }
    }

    if values.is_empty() {
        if field.required {
            errors.push(FieldError {
                field: name,
                message: format!("{} is required", field.label),
            });
        } else if let Err(err) = active.try_set(field.column, Value::Json(None)) {
            errors.push(FieldError {
                field: name,
                message: err.to_string(),
            });
        }
        return;
    }

    let allowed: Vec<&str> = field
        .options
        .iter()
        .map(|(value, _)| value.as_str())
        .collect();
    let unknown: Vec<&str> = values
        .iter()
        .copied()
        .filter(|value| !allowed.contains(value))
        .collect();
    if !unknown.is_empty() {
        errors.push(FieldError {
            field: name,
            message: format!("invalid choice(s): {}", unknown.join(", ")),
        });
        return;
    }

    let array = serde_json::Value::Array(
        values
            .into_iter()
            .map(|value| serde_json::Value::String(value.to_string()))
            .collect(),
    );
    if let Err(err) = active.try_set(field.column, Value::Json(Some(Box::new(array)))) {
        errors.push(FieldError {
            field: name,
            message: err.to_string(),
        });
    }
}

/// Apply one rich text field: the submitted HTML is sanitized against the
/// field's preset at the persistence boundary, so no write path can store
/// unsanitized markup (docs/16 §8.2).
fn apply_rich_text<E>(
    field: &crate::resource::FormField<E::Column>,
    input: &FormInput,
    active: &mut E::ActiveModel,
    errors: &mut Vec<FieldError>,
) where
    E: EntityTrait,
{
    let name = field.column.as_str().to_string();
    let submitted = input.get_all(&name);
    if submitted.len() > 1 {
        errors.push(FieldError {
            field: name,
            message: format!(
                "{} was submitted {} times; submit one value",
                field.label,
                submitted.len()
            ),
        });
        return;
    }
    let raw = input.get(&name).unwrap_or_default();
    if raw.trim().is_empty() {
        if field.required {
            errors.push(FieldError {
                field: name,
                message: format!("{} is required", field.label),
            });
        }
        return;
    }
    match crate::rich_text::sanitize(raw, field.preset) {
        Ok(clean) => {
            if let Err(err) = active.try_set(field.column, Value::String(Some(clean.into_inner())))
            {
                errors.push(FieldError {
                    field: name,
                    message: err.to_string(),
                });
            }
        }
        Err(message) => errors.push(FieldError {
            field: name,
            message,
        }),
    }
}

/// Apply one repeater field.
///
/// Rows are grouped by their submitted key; rows whose submitted values are
/// all empty are dropped. Every subfield is validated (required, number,
/// date, email, allowlisted select) and errors are reported per cell as
/// `{field}[{key}][{subfield}]`. The result is stored as a JSON array of
/// objects, and nothing is written when any row has an error.
fn apply_repeater<E>(
    field: &crate::resource::FormField<E::Column>,
    input: &FormInput,
    active: &mut E::ActiveModel,
    errors: &mut Vec<FieldError>,
) where
    E: EntityTrait,
{
    let name = field.column.as_str().to_string();
    let mut items: Vec<serde_json::Value> = Vec::new();
    let mut failed = false;

    for (key, pairs) in input.repeater_rows(&name) {
        if pairs.iter().all(|(_, value)| value.trim().is_empty()) {
            continue;
        }
        if items.len() >= field.max_items {
            errors.push(FieldError {
                field: name,
                message: format!("at most {} items are allowed", field.max_items),
            });
            return;
        }
        let mut object = serde_json::Map::new();
        for subfield in &field.subfields {
            let value = pairs
                .iter()
                .rev()
                .find(|(submitted, _)| submitted == &subfield.name)
                .map(|(_, value)| value.trim())
                .unwrap_or_default();
            let error_field = format!("{name}[{key}][{}]", subfield.name);
            if value.is_empty() {
                if subfield.required {
                    errors.push(FieldError {
                        field: error_field,
                        message: format!("{} is required", subfield.label),
                    });
                    failed = true;
                }
                continue;
            }
            let invalid = match subfield.kind {
                crate::resource::FieldKind::Select => {
                    !subfield.options.iter().any(|(option, _)| option == value)
                }
                crate::resource::FieldKind::Number => value.parse::<f64>().is_err(),
                crate::resource::FieldKind::Date => {
                    sea_orm::prelude::Date::parse_from_str(value, "%Y-%m-%d").is_err()
                }
                crate::resource::FieldKind::Email => !value.contains('@'),
                _ => false,
            };
            if invalid {
                let message = match subfield.kind {
                    crate::resource::FieldKind::Select => "invalid choice",
                    crate::resource::FieldKind::Number => "must be a number",
                    crate::resource::FieldKind::Date => "must be a date (YYYY-MM-DD)",
                    _ => "must be an email address",
                };
                errors.push(FieldError {
                    field: error_field,
                    message: message.to_string(),
                });
                failed = true;
                continue;
            }
            object.insert(
                subfield.name.clone(),
                serde_json::Value::String(value.to_string()),
            );
        }
        items.push(serde_json::Value::Object(object));
    }

    if failed {
        return;
    }
    if items.is_empty() {
        if field.required {
            errors.push(FieldError {
                field: name,
                message: format!("{} is required", field.label),
            });
        } else if let Err(err) = active.try_set(field.column, Value::Json(None)) {
            errors.push(FieldError {
                field: name,
                message: err.to_string(),
            });
        }
        return;
    }
    if let Err(err) = active.try_set(
        field.column,
        Value::Json(Some(Box::new(serde_json::Value::Array(items)))),
    ) {
        errors.push(FieldError {
            field: name,
            message: err.to_string(),
        });
    }
}

fn db_error(err: DbErr) -> AdminError {
    AdminError::Internal(err.to_string())
}

/// Render a SeaORM value for display in HTML.
///
/// Dates render as `YYYY-MM-DD` (also the value a date form input
/// submits) and timestamps as `YYYY-MM-DD HH:MM`.
pub(crate) fn value_display(value: &Value) -> String {
    match value {
        Value::String(Some(s)) => s.to_string(),
        Value::Int(Some(i)) => i.to_string(),
        Value::BigInt(Some(i)) => i.to_string(),
        Value::Bool(Some(b)) => b.to_string(),
        Value::Uuid(Some(u)) => u.to_string(),
        Value::Float(Some(f)) => f.to_string(),
        Value::Double(Some(f)) => f.to_string(),
        Value::Decimal(Some(d)) => d.to_string(),
        Value::Json(Some(j)) => j.to_string(),
        Value::ChronoDate(Some(d)) => d.format("%Y-%m-%d").to_string(),
        Value::ChronoDateTimeUtc(Some(dt)) => dt.format("%Y-%m-%d %H:%M").to_string(),
        Value::ChronoDateTimeWithTimeZone(Some(dt)) => dt.format("%Y-%m-%d %H:%M").to_string(),
        Value::ChronoDateTime(Some(dt)) => dt.format("%Y-%m-%d %H:%M").to_string(),
        Value::String(None)
        | Value::Int(None)
        | Value::BigInt(None)
        | Value::Bool(None)
        | Value::Uuid(None)
        | Value::Float(None)
        | Value::Double(None)
        | Value::Decimal(None)
        | Value::Json(None)
        | Value::ChronoDate(None)
        | Value::ChronoDateTimeUtc(None)
        | Value::ChronoDateTimeWithTimeZone(None)
        | Value::ChronoDateTime(None) => String::new(),
        other => format!("{other:?}"),
    }
}

/// String items of a JSON-array value (multi-select echo-back). Non-array
/// JSON and non-JSON values yield an empty list; non-string items are
/// rendered as their JSON text.
pub(crate) fn json_array_strings(value: &Value) -> Vec<String> {
    match value {
        Value::Json(Some(json)) => match json.as_ref() {
            serde_json::Value::Array(items) => items
                .iter()
                .map(|item| match item {
                    serde_json::Value::String(text) => text.clone(),
                    other => other.to_string(),
                })
                .collect(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// Parse raw form text into a SeaORM value according to the column type.
pub(crate) fn value_from_input(col_type: &ColumnType, raw: &str) -> Result<Value, String> {
    match col_type {
        ColumnType::Char(_) | ColumnType::String(_) | ColumnType::Text => {
            Ok(Value::String(Some(raw.to_string())))
        }
        ColumnType::TinyInteger => parse::<i8>(raw).map(|v| Value::TinyInt(Some(v))),
        ColumnType::SmallInteger => parse::<i16>(raw).map(|v| Value::SmallInt(Some(v))),
        ColumnType::Integer => parse::<i32>(raw).map(|v| Value::Int(Some(v))),
        ColumnType::BigInteger => parse::<i64>(raw).map(|v| Value::BigInt(Some(v))),
        ColumnType::TinyUnsigned => parse::<u8>(raw).map(|v| Value::TinyUnsigned(Some(v))),
        ColumnType::SmallUnsigned => parse::<u16>(raw).map(|v| Value::SmallUnsigned(Some(v))),
        ColumnType::Unsigned => parse::<u32>(raw).map(|v| Value::Unsigned(Some(v))),
        ColumnType::BigUnsigned => parse::<u64>(raw).map(|v| Value::BigUnsigned(Some(v))),
        ColumnType::Float => parse::<f32>(raw).map(|v| Value::Float(Some(v))),
        ColumnType::Double => parse::<f64>(raw).map(|v| Value::Double(Some(v))),
        ColumnType::Uuid => Uuid::parse_str(raw)
            .map(|u| Value::Uuid(Some(u)))
            .map_err(|e| e.to_string()),
        ColumnType::Date => raw
            .trim()
            .parse::<sea_orm::prelude::Date>()
            .map(|d| Value::ChronoDate(Some(d)))
            .map_err(|_| format!("invalid date (expected YYYY-MM-DD): {raw}")),
        ColumnType::DateTime => parse_naive_datetime(raw).map(|dt| Value::ChronoDateTime(Some(dt))),
        ColumnType::Timestamp => {
            parse_naive_datetime(raw).map(|dt| Value::ChronoDateTimeUtc(Some(dt.and_utc())))
        }
        ColumnType::TimestampWithTimeZone => parse_naive_datetime(raw)
            .map(|dt| Value::ChronoDateTimeWithTimeZone(Some(dt.and_utc().fixed_offset()))),
        ColumnType::Time => {
            let raw = raw.trim();
            sea_orm::prelude::Time::parse_from_str(raw, "%H:%M")
                .or_else(|_| sea_orm::prelude::Time::parse_from_str(raw, "%H:%M:%S"))
                .map(|t| Value::ChronoTime(Some(t)))
                .map_err(|_| format!("invalid time (expected HH:MM): {raw}"))
        }
        ColumnType::Json | ColumnType::JsonBinary => serde_json::from_str::<serde_json::Value>(raw)
            .map(|value| Value::Json(Some(Box::new(value))))
            .map_err(|err| format!("invalid JSON: {err}")),
        other => Err(format!("unsupported column type: {other:?}")),
    }
}

/// Parse a submitted date or date-and-time value into a naive datetime.
///
/// Accepts the browser formats `YYYY-MM-DDTHH:MM[:SS]` (datetime-local),
/// the stored display format `YYYY-MM-DD HH:MM[:SS]`, and a bare
/// `YYYY-MM-DD` (midnight).
fn parse_naive_datetime(raw: &str) -> Result<sea_orm::prelude::DateTime, String> {
    let raw = raw.trim();
    for format in [
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
    ] {
        if let Ok(dt) = sea_orm::prelude::DateTime::parse_from_str(raw, format) {
            return Ok(dt);
        }
    }
    raw.parse::<sea_orm::prelude::Date>()
        .map_err(|_| format!("invalid date/time (expected YYYY-MM-DD or YYYY-MM-DDTHH:MM): {raw}"))
        .and_then(|date| {
            date.and_hms_opt(0, 0, 0)
                .ok_or_else(|| format!("invalid date/time: {raw}"))
        })
}

fn parse<T>(raw: &str) -> Result<T, String>
where
    T: std::str::FromStr,
{
    raw.trim()
        .parse()
        .map_err(|_| format!("invalid value for this field: {raw}"))
}

/// Apply relation-managed foreign keys from allowlisted form input.
fn apply_relations<A>(
    active: &mut A,
    relations: &[Arc<dyn RelationOps>],
    input: &FormInput,
    insert: bool,
    errors: &mut Vec<FieldError>,
) where
    A: ActiveModelTrait,
{
    for relation in relations {
        let Ok(column) = <A::Entity as EntityTrait>::Column::from_str(relation.fk()) else {
            continue;
        };
        let name = relation.fk().to_string();
        let submitted = input.get_all(&name);
        if submitted.len() > 1 {
            errors.push(FieldError {
                field: name,
                message: format!(
                    "{} was submitted {} times; submit one value",
                    relation.label(),
                    submitted.len()
                ),
            });
            continue;
        }
        let raw = input.get(&name).unwrap_or_default();

        if raw.trim().is_empty() {
            if insert {
                if !relation.nullable() {
                    errors.push(FieldError {
                        field: name,
                        message: format!("{} is required", relation.label()),
                    });
                }
            } else if relation.nullable() && input.contains_key(&name) {
                if let Err(err) = active.try_set(column, null_value(column.def().get_column_type()))
                {
                    errors.push(FieldError {
                        field: name,
                        message: err.to_string(),
                    });
                }
            }
            continue;
        }

        match value_from_input(column.def().get_column_type(), raw) {
            Ok(value) => {
                if let Err(err) = active.try_set(column, value) {
                    errors.push(FieldError {
                        field: name,
                        message: err.to_string(),
                    });
                }
            }
            Err(msg) => errors.push(FieldError {
                field: name,
                message: msg,
            }),
        }
    }
}

/// Typed NULL for a column, used when clearing a nullable relation.
fn null_value(col_type: &ColumnType) -> Value {
    match col_type {
        ColumnType::Boolean => Value::Bool(None),
        ColumnType::TinyInteger => Value::TinyInt(None),
        ColumnType::SmallInteger => Value::SmallInt(None),
        ColumnType::Integer => Value::Int(None),
        ColumnType::BigInteger => Value::BigInt(None),
        ColumnType::TinyUnsigned => Value::TinyUnsigned(None),
        ColumnType::SmallUnsigned => Value::SmallUnsigned(None),
        ColumnType::Unsigned => Value::Unsigned(None),
        ColumnType::BigUnsigned => Value::BigUnsigned(None),
        ColumnType::Float => Value::Float(None),
        ColumnType::Double => Value::Double(None),
        ColumnType::Uuid => Value::Uuid(None),
        _ => Value::String(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_input_parses_iso_dates_and_rejects_garbage() {
        let parsed = value_from_input(&ColumnType::Date, "2026-12-19").expect("date must parse");
        assert_eq!(value_display(&parsed), "2026-12-19");
        assert!(value_from_input(&ColumnType::Date, "19/12/2026").is_err());
        assert!(value_from_input(&ColumnType::Date, "not-a-date").is_err());
    }

    #[test]
    fn like_wildcards_are_escaped() {
        assert_eq!(escape_like("100%"), "100\\%");
        assert_eq!(escape_like("a_b"), "a\\_b");
        assert_eq!(escape_like("a\\b"), "a\\\\b");
        assert_eq!(escape_like("plain"), "plain");
    }

    #[test]
    fn datetime_input_accepts_browser_and_stored_formats() {
        let dt = value_from_input(&ColumnType::DateTime, "2026-12-19T14:30")
            .expect("datetime-local value must parse");
        assert_eq!(value_display(&dt), "2026-12-19 14:30");

        let tz = value_from_input(&ColumnType::TimestampWithTimeZone, "2026-12-19 14:30")
            .expect("stored format must parse");
        assert!(matches!(tz, Value::ChronoDateTimeWithTimeZone(Some(_))));

        let utc = value_from_input(&ColumnType::Timestamp, "2026-12-19T14:30")
            .expect("timestamp must parse");
        assert!(matches!(utc, Value::ChronoDateTimeUtc(Some(_))));

        let midnight = value_from_input(&ColumnType::DateTime, "2026-12-19")
            .expect("date-only means midnight");
        assert_eq!(value_display(&midnight), "2026-12-19 00:00");

        assert!(value_from_input(&ColumnType::DateTime, "not a date").is_err());
    }

    #[test]
    fn time_and_json_inputs_are_parsed_and_validated() {
        assert!(matches!(
            value_from_input(&ColumnType::Time, "14:30"),
            Ok(Value::ChronoTime(Some(_)))
        ));
        assert!(value_from_input(&ColumnType::Time, "25:99").is_err());

        let json =
            value_from_input(&ColumnType::Json, r#"{"a": 1}"#).expect("valid JSON must parse");
        assert_eq!(value_display(&json), r#"{"a":1}"#);
        assert!(value_from_input(&ColumnType::Json, "{not json").is_err());
    }

    mod multi_select {
        use super::*;
        use crate::resource::FormField;
        use sea_orm::ActiveValue;

        mod demo {
            use sea_orm::entity::prelude::*;

            #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
            #[sea_orm(table_name = "demo_records")]
            pub struct Model {
                #[sea_orm(primary_key)]
                pub id: i64,
                pub title: Option<String>,
                pub tags: Option<Json>,
            }

            #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
            pub enum Relation {}

            impl ActiveModelBehavior for ActiveModel {}
        }

        fn form(required: bool) -> crate::resource::Form<demo::Column> {
            let field =
                FormField::multi_select(demo::Column::Tags, "Tags", vec![("a", "A"), ("b", "B")]);
            let field = if required { field.required() } else { field };
            Form::new().field(field)
        }

        fn apply(
            form: &crate::resource::Form<demo::Column>,
            pairs: &[(&str, &str)],
        ) -> (demo::ActiveModel, Vec<FieldError>) {
            let input = FormInput::from_pairs(
                pairs
                    .iter()
                    .map(|(key, value)| (String::from(*key), String::from(*value)))
                    .collect(),
            );
            let mut active: demo::ActiveModel = Default::default();
            let mut errors = Vec::new();
            apply_form_fields::<demo::Entity>(form, &input, &mut active, &mut errors)
                .expect("no hard error");
            (active, errors)
        }

        #[test]
        fn stores_deduped_allowlisted_values_as_json() {
            let (active, errors) =
                apply(&form(false), &[("tags", "b"), ("tags", "a"), ("tags", "b")]);
            assert!(errors.is_empty(), "got: {errors:?}");
            match active.tags {
                ActiveValue::Set(Some(value)) => {
                    assert_eq!(value, serde_json::json!(["b", "a"]));
                }
                other => panic!("unexpected active value: {other:?}"),
            }
        }

        #[test]
        fn rejects_unknown_options_and_writes_nothing() {
            let (active, errors) = apply(&form(false), &[("tags", "a"), ("tags", "zzz")]);
            assert!(
                errors
                    .iter()
                    .any(|error| error.message.contains("invalid choice(s): zzz")),
                "got: {errors:?}"
            );
            assert!(matches!(active.tags, ActiveValue::NotSet));
        }

        #[test]
        fn caps_the_raw_value_count_before_dedup() {
            let many: Vec<(&str, &str)> = (0..51).map(|_| ("tags", "a")).collect();
            let (_, errors) = apply(&form(false), &many);
            assert!(
                errors
                    .iter()
                    .any(|error| error.message.contains("at most 50")),
                "got: {errors:?}"
            );
        }

        #[test]
        fn empty_selection_clears_nullable_and_fails_required() {
            let (active, errors) = apply(&form(false), &[]);
            assert!(errors.is_empty(), "got: {errors:?}");
            assert!(matches!(active.tags, ActiveValue::Set(None)));

            let (_, errors) = apply(&form(true), &[]);
            assert!(
                errors
                    .iter()
                    .any(|error| error.message.contains("Tags is required")),
                "got: {errors:?}"
            );
        }

        #[test]
        fn repeated_key_on_single_value_field_is_an_error() {
            let form = Form::new().field(FormField::text(demo::Column::Title, "Title"));
            let (active, errors) = apply(&form, &[("title", "one"), ("title", "two")]);
            assert!(
                errors
                    .iter()
                    .any(|error| error.message.contains("submitted 2 times")),
                "got: {errors:?}"
            );
            assert!(matches!(active.title, ActiveValue::NotSet));
        }

        fn repeater_form() -> crate::resource::Form<demo::Column> {
            Form::new().field(
                FormField::repeater(demo::Column::Tags, "Items")
                    .fields(vec![
                        crate::resource::form::RepeaterField::text("label", "Label").required(),
                        crate::resource::form::RepeaterField::number("qty", "Qty"),
                        crate::resource::form::RepeaterField::select(
                            "unit",
                            "Unit",
                            vec![("kg", "kg"), ("pcs", "pcs")],
                        ),
                    ])
                    .max_items(2),
            )
        }

        #[test]
        fn repeater_groups_rows_and_drops_fully_empty_ones() {
            let (active, errors) = apply(
                &repeater_form(),
                &[
                    ("tags[u1][label]", "Apples"),
                    ("tags[u1][qty]", "3"),
                    ("tags[u1][unit]", "kg"),
                    ("tags[u2][label]", ""),
                    ("tags[u2][qty]", " "),
                ],
            );
            assert!(errors.is_empty(), "got: {errors:?}");
            match active.tags {
                ActiveValue::Set(Some(value)) => assert_eq!(
                    value,
                    serde_json::json!([{ "label": "Apples", "qty": "3", "unit": "kg" }])
                ),
                other => panic!("unexpected active value: {other:?}"),
            }
        }

        #[test]
        fn repeater_reports_per_cell_errors_and_writes_nothing() {
            let (active, errors) = apply(
                &repeater_form(),
                &[
                    ("tags[u1][label]", ""),
                    ("tags[u1][qty]", "many"),
                    ("tags[u1][unit]", "tonnes"),
                ],
            );
            let fields: Vec<&str> = errors.iter().map(|error| error.field.as_str()).collect();
            assert!(fields.contains(&"tags[u1][label]"), "got: {fields:?}");
            assert!(fields.contains(&"tags[u1][qty]"), "got: {fields:?}");
            assert!(fields.contains(&"tags[u1][unit]"), "got: {fields:?}");
            assert!(matches!(active.tags, ActiveValue::NotSet));
        }

        #[test]
        fn repeater_caps_the_item_count() {
            let (_, errors) = apply(
                &repeater_form(),
                &[
                    ("tags[u1][label]", "A"),
                    ("tags[u2][label]", "B"),
                    ("tags[u3][label]", "C"),
                ],
            );
            assert!(
                errors
                    .iter()
                    .any(|error| error.message.contains("at most 2 items")),
                "got: {errors:?}"
            );
        }

        #[test]
        fn rich_text_values_are_sanitized_before_write() {
            let form = Form::new().field(FormField::rich_text(demo::Column::Title, "Content"));
            let (active, errors) = apply(
                &form,
                &[(
                    "title",
                    "<p>Hi</p><script>alert(1)</script><a href=\"javascript:x\">l</a>",
                )],
            );
            assert!(errors.is_empty(), "got: {errors:?}");
            match active.title {
                ActiveValue::Set(Some(value)) => {
                    assert!(value.contains("<p>Hi</p>"), "got: {value}");
                    assert!(!value.contains("<script"), "got: {value}");
                    assert!(!value.contains("javascript:"), "got: {value}");
                }
                other => panic!("unexpected active value: {other:?}"),
            }
        }

        #[test]
        fn json_array_strings_reads_arrays_only() {
            let array = Value::Json(Some(Box::new(serde_json::json!(["x", 2]))));
            assert_eq!(json_array_strings(&array), vec!["x", "2"]);
            let object = Value::Json(Some(Box::new(serde_json::json!({ "a": 1 }))));
            assert!(json_array_strings(&object).is_empty());
            assert!(json_array_strings(&Value::String(Some("x".to_string()))).is_empty());
        }
    }

    #[test]
    fn timestamps_display_compactly() {
        let text = value_display(&Value::ChronoDateTimeUtc(Some(
            sea_orm::prelude::DateTimeUtc::from_timestamp(1_766_100_000, 0)
                .expect("timestamp must be valid"),
        )));
        assert!(text.starts_with("20"), "got: {text}");
        assert_eq!(text.len(), "2026-12-19 00:00".len(), "got: {text}");
        assert_eq!(
            value_display(&Value::ChronoDateTimeUtc(None)),
            "",
            "null timestamps render empty"
        );
    }
}
