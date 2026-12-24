use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Базовая миграция также принимает существующие таблицы локальной версии с INT.
    if !tx.schema().has_table("people").await? {
        tx.schema()
            .create("people", |t| {
                t.increments("id");
                t.string("phone").unique();
                t.string("fullname");
            })
            .await?;
    }
    if !tx.schema().has_table("sessions").await? {
        tx.schema()
            .create("sessions", |t| {
                t.increments("id");
                t.uuid("token")
                    .unique()
                    .default(db::raw!("gen_random_uuid()"));
                t.string("phone");
                t.string("account_role");
                t.timestamp_tz("expires");
                t.foreign(["phone"]).references("people", ["phone"]);
            })
            .await?;
    }
    Ok(())
}
