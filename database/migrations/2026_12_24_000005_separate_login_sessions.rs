use laravel::db::Transaction;

// Освобождаем имя sessions для стандартного хранилища Laravel, сохраняя выданные токены.
pub async fn migrate(tx:&mut Transaction<'_>)->laravel::Result<()> {
    if tx.schema().has_column("sessions","account_role").await?{
        tx.schema().rename("sessions","login_sessions").await?;
    }
    Ok(())
}
