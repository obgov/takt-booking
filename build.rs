fn main() {
    // Добавление миграции или изменение снимка схемы требует пересборки приложения.
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
}
