// Historical migrations are kept around for the record even after their
// contents stop being referenced elsewhere; don't warn about that.
#![allow(dead_code)]

pub use sea_orm_migration::prelude::*;

mod m20260708_000001_create_core_tables;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(m20260708_000001_create_core_tables::Migration)]
    }
}
