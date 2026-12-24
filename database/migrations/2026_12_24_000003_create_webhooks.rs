use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // ID события совпадает с ID брони. Отмена брони не удаляет историю.
    if !tx.schema().has_table("events").await? {
        tx.schema()
            .create("events", |t| {
                t.integer("id").primary();
                t.jsonb("payload");
                t.boolean("sent").default(false);
                t.boolean("confirmed").default(false);
            })
            .await?;
    }
    if !tx.schema().has_table("webhook_outbox").await? {
        tx.schema()
            .create("webhook_outbox", |t| {
                t.integer("id").primary();
                t.foreign(["id"]).references("events", ["id"]);
            })
            .await?;
    }
    if !tx.schema().has_table("received").await? {
        tx.schema()
            .create("received", |t| {
                t.integer("id").primary();
                t.jsonb("payload");
            })
            .await?;
    }
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS events_unconfirmed ON events(id) WHERE NOT confirmed"
    )
    .statement()
    .await?;
    Ok(())
}
