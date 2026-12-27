use rusqlite::{Connection, OptionalExtension, params};

use crate::domain::company::{names_equal, Company, CompanyListItem};
use crate::error::AppError;

pub fn get_all(connection: &Connection) -> Result<Vec<CompanyListItem>, AppError> {
    let mut statement = connection.prepare(
        "SELECT
            c.id,
            c.name,
            c.created_at_ms,
            COALESCE(SUM(
                CASE
                    WHEN e.id IS NOT NULL
                     AND strftime('%Y-%m', e.started_at_ms / 1000, 'unixepoch', 'localtime')
                       = strftime('%Y-%m', 'now', 'localtime')
                    THEN e.duration_seconds
                    ELSE 0
                END
            ), 0) AS month_duration_seconds,
            MAX(e.started_at_ms) AS last_entry_at_ms
         FROM companies c
         LEFT JOIN entries e ON e.company_id = c.id
         GROUP BY c.id
         ORDER BY c.name COLLATE NOCASE, c.id",
    )?;

    let rows = statement.query_map([], |row| {
        Ok(CompanyListItem {
            id: row.get(0)?,
            name: row.get(1)?,
            created_at_ms: row.get(2)?,
            month_duration_seconds: row.get(3)?,
            last_entry_at_ms: row.get(4)?,
        })
    })?;

    let mut companies = Vec::new();
    for row in rows {
        companies.push(row?);
    }
    Ok(companies)
}

pub fn get(connection: &Connection, id: i64) -> Result<Company, AppError> {
    connection
        .query_row(
            "SELECT id, name, created_at_ms FROM companies WHERE id = ?1",
            [id],
            |row| {
                Ok(Company {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at_ms: row.get(2)?,
                })
            },
        )
        .optional()?
        .ok_or_else(|| AppError::not_found("Nie znaleziono firmy."))
}

pub fn insert(connection: &Connection, name: &str, created_at_ms: i64) -> Result<Company, AppError> {
    connection.execute(
        "INSERT INTO companies (name, created_at_ms) VALUES (?1, ?2)",
        params![name, created_at_ms],
    )?;

    Ok(Company {
        id: connection.last_insert_rowid(),
        name: name.to_string(),
        created_at_ms,
    })
}

pub fn rename(connection: &Connection, id: i64, name: &str) -> Result<Company, AppError> {
    let updated = connection.execute(
        "UPDATE companies SET name = ?1 WHERE id = ?2",
        params![name, id],
    )?;
    if updated == 0 {
        return Err(AppError::not_found("Nie znaleziono firmy."));
    }
    get(connection, id)
}

pub fn delete(connection: &Connection, id: i64) -> Result<(), AppError> {
    let transaction = connection.unchecked_transaction()?;

    let exists: i64 = transaction.query_row(
        "SELECT COUNT(*) FROM companies WHERE id = ?1",
        [id],
        |row| row.get(0),
    )?;
    if exists == 0 {
        return Err(AppError::not_found("Nie znaleziono firmy."));
    }

    transaction.execute(
        "UPDATE entries SET company_id = NULL WHERE company_id = ?1",
        [id],
    )?;
    transaction.execute(
        "UPDATE settings SET last_company_id = NULL WHERE last_company_id = ?1",
        [id],
    )?;
    transaction.execute("DELETE FROM companies WHERE id = ?1", [id])?;
    transaction.commit()?;
    Ok(())
}

pub fn name_taken(
    connection: &Connection,
    name: &str,
    except_id: Option<i64>,
) -> Result<bool, AppError> {
    let mut statement = connection.prepare("SELECT id, name FROM companies")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;

    for row in rows {
        let (id, existing_name) = row?;
        if except_id == Some(id) {
            continue;
        }
        if names_equal(&existing_name, name) {
            return Ok(true);
        }
    }

    Ok(false)
}

pub fn exists(connection: &Connection, id: i64) -> Result<bool, AppError> {
    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM companies WHERE id = ?1",
        [id],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}
