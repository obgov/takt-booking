//! Профиль хранится по номеру телефона. Роль выбирается для каждой сессии входа.

use crate::{
    bookings::{BookingRequest, Operation},
    models::{LoginSession, Person},
};
use laravel::{
    Result, abort_with,
    model::create,
    str::Uuid,
    time::{Dates, ToSpan},
};

pub struct Account {
    pub person: Person,
    pub role: String,
    /// Появляется только при входе и передаётся обработчику для установки cookie.
    pub new_token: Option<Uuid>,
}

pub(crate) async fn resolve(input: &BookingRequest, session: Option<LoginSession>) -> Result<Option<Account>> {
    // Удаление прежней сессии откатится, если новый вход завершится ошибкой.
    let op = input.operation();
    if matches!(op, Operation::Logout | Operation::Login) {
        if let Some(session) = session {
            session.delete().await?;
        }
        if op == Operation::Logout {
            return Ok(None);
        }
        return login(input).await.map(Some);
    }
    let Some(session) = session else {
        return Ok(None);
    };
    let person = Person::query()
        .filter(Person::phone.eq(session.phone))
        .first_or_fail()
        .await?;
    Ok(Some(Account {
        person,
        role: session.account_role,
        new_token: None,
    }))
}

async fn login(input: &BookingRequest) -> Result<Account> {
    if input.code.as_deref() != Some("0000") {
        return Err(abort_with(400, "Неверный код"));
    }
    let role = input.role.as_deref().unwrap_or("client");
    if !matches!(role, "client" | "admin") {
        return Err(abort_with(400, "Неизвестная роль"));
    }
    // Форматирование номера и российский префикс 8 приводим к одному ключу профиля.
    let mut phone: String = input
        .phone
        .as_deref()
        .unwrap_or_default()
        .chars()
        .filter(char::is_ascii_digit)
        .collect();
    if phone.len() == 11 && phone.starts_with('8') {
        phone.replace_range(..1, "7");
    }
    if !(10..=15).contains(&phone.len()) {
        return Err(abort_with(400, "Проверьте телефон"));
    }

    // Имя требуется при создании профиля. При повторном входе используется сохранённое имя.
    let person = match Person::query().filter(Person::phone.eq(&phone)).first().await? {
        Some(person) => person,
        None => {
            let name = input.name.as_deref().unwrap_or_default().trim();
            if name.split_whitespace().count() < 2 || name.chars().count() > 80 {
                return Err(abort_with(400, "Укажите имя и фамилию"));
            }
            Person::first_or_create(
                Person::phone.eq(&phone),
                create!(Person {
                    phone: &phone,
                    fullname: name
                }),
            )
            .await?
        }
    };
    let session = create!(LoginSession {
        phone,
        account_role: role,
        expires: laravel::now().plus(1.day()).timestamp()
    })
    .await?;
    Ok(Account {
        person,
        role: role.to_owned(),
        new_token: Some(session.token),
    })
}
