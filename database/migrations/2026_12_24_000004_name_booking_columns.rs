use laravel::db::{self, Transaction};

// Обновляем локальную базу предыдущей версии без потери записей.
// Публичный JSON сохраняет короткие имена полей для совместимости с клиентом.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "DROP FUNCTION IF EXISTS booking_api(jsonb,text)")
        .statement()
        .await?;
    db::query!(tx, "DROP FUNCTION IF EXISTS slot_capacity(jsonb,bigint)")
        .statement()
        .await?;
    if tx.schema().has_column("bookings", "c").await? {
        tx.schema()
            .alter("bookings", |t| {
                t.rename_column("c", "calendar");
                t.rename_column("p", "phone");
                t.rename_column("t", "starts_at");
            })
            .await?;
    }
    if !tx
        .schema()
        .has_index("bookings", ["phone", "starts_at"])
        .await?
    {
        tx.schema()
            .alter("bookings", |t| {
                t.index(["phone", "starts_at"]);
            })
            .await?;
    }
    Ok(())
}
