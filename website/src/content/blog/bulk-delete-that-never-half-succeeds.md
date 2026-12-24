---
title: "Bulk delete that never half-succeeds"
description: "A batch delete should be all or nothing. Why 0.2 moves bulk delete into one transaction, audits after commit, and removes files last."
publishedAt: 2026-12-22
category: engineering
author: Loco Admin Team
image: /blog/covers/bulk-delete-that-never-half-succeeds.svg
imageAlt: "A row of records with two checked boxes, a single unified transaction bracket, and a clean check mark."
---

Bulk delete has an awkward failure mode: delete nine records successfully, fail on the tenth, and leave the administrator with half a batch and no clear way to retry. Version 0.2 removes that state for the built-in `SeaOrmResource`.

## One transaction, not a loop

The resource contract has a `delete_many` method. Its default implementation is still a simple loop so custom resources keep working, but `SeaOrmResource` now overrides it with a single database transaction. If any id is invalid or any delete fails, the transaction rolls back and none of the selected records disappear.

The handler still limits a request to 50 ids and requires server-side `Action::Delete`. Both constraints are checked before the transaction starts.

## Files and audit events wait for the commit

Deleting rows is not the only side effect. Uploaded files and audit records must follow the same success boundary:

- **Audit events** are written one per id only after the transaction commits. A rolled-back batch produces no audit rows.
- **Uploaded files** are collected before the rows disappear, then removed only after the commit. Cleanup happens last and a failed storage delete is logged rather than surfaced as a failed request.

That ordering matters. Removing files before the database confirms the delete would make a rollback lose data that still belongs to a record. Firing audit events during the loop could report deletions that never happened.

## What if you implement `ResourceOps` yourself?

`delete_many` is a defaulted trait method, so existing custom implementations compile unchanged. The default is a loop and is not atomic. If your backend can run a transaction, override `delete_many` the same way `SeaOrmResource` does.

## Why the cap stays

An atomic delete is safer, but it is not free. Each record may have uploads, relation rows and audit hooks. The 50-record cap keeps a single admin request bounded in time and memory. Larger cleanup tasks belong in a background job owned by the host application.

The full contract is documented in the [Resources guide](/guides/resources/#bulk-delete), and the release-wide changes are listed in the [0.2.0 announcement](/blog/loco-admin-0-2-0-secure-by-default/).
