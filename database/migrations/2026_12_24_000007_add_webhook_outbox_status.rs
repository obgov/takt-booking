use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("webhook_outbox", |table| {
            table.text("status").default("pending");
            table.check(
                "webhook_outbox_status_check",
                col("status").is_in(["pending", "in_progress", "processed"]),
            );
            table.index(["status", "id"]);
        })
        .await
}
