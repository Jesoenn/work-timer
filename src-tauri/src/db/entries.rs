use rusqlite::Connection;

use crate::domain::entry::Entry;
use crate::error::AppError;

pub fn get_range(
    connection: &Connection,
    from_ms: i64,
    to_ms: i64,
) -> Result<Vec<Entry>, AppError> {
    let mut statement = connection.prepare(
        "SELECT
            id,
            company_id,
            company_name,
            started_at_ms,
            stopped_at_ms,
            duration_seconds,
            note
         FROM entries
         WHERE started_at_ms >= ?1 AND started_at_ms <= ?2
         ORDER BY started_at_ms DESC, id DESC",
    )?;

    let rows = statement.query_map([from_ms, to_ms], |row| {
        Ok(Entry {
            id: row.get(0)?,
            company_id: row.get(1)?,
            company_name: row.get(2)?,
            started_at_ms: row.get(3)?,
            stopped_at_ms: row.get(4)?,
            duration_seconds: row.get(5)?,
            note: row.get(6)?,
        })
    })?;

    let mut entries = Vec::new();
    for row in rows {
        entries.push(row?);
    }
    Ok(entries)
}

pub fn delete(connection: &Connection, id: i64) -> Result<(), AppError> {
    let deleted = connection.execute("DELETE FROM entries WHERE id = ?1", [id])?;
    if deleted == 0 {
        return Err(AppError::not_found("Nie znaleziono wpisu."));
    }
    Ok(())
}
