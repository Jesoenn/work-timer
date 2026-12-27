use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::Path;

use rusqlite::Connection;

use crate::db::migrate;
use crate::error::AppError;

const DB_FILE_NAME: &str = "pracomierz.db";
const SQLITE_HEADER: &[u8; 16] = b"SQLite format 3\0";

pub fn open_database(app_data_dir: &Path) -> Result<Connection, AppError> {
    fs::create_dir_all(app_data_dir)?;

    let db_path = app_data_dir.join(DB_FILE_NAME);
    if db_path.exists() {
        ensure_existing_file_is_sqlite(&db_path)?;
    }

    let connection = Connection::open(&db_path).map_err(|error| {
        eprintln!("Nie udało się otworzyć bazy: {error}");
        AppError::from(error)
    })?;

    connection.pragma_update(None, "foreign_keys", true)?;
    ensure_integrity(&connection)?;
    migrate::run(&connection)?;

    Ok(connection)
}

fn ensure_existing_file_is_sqlite(db_path: &Path) -> Result<(), AppError> {
    let metadata = fs::metadata(db_path)?;
    if metadata.len() == 0 {
        return Ok(());
    }

    let mut file = File::open(db_path)?;
    let mut header = [0u8; 16];
    match file.read_exact(&mut header) {
        Ok(()) if &header == SQLITE_HEADER => Ok(()),
        Ok(()) => {
            eprintln!(
                "Plik bazy nie ma nagłówka SQLite: {}",
                db_path.display()
            );
            Err(AppError::corrupt_db())
        }
        Err(error) if error.kind() == ErrorKind::UnexpectedEof => {
            eprintln!(
                "Plik bazy jest za krótki, żeby być SQLite: {}",
                db_path.display()
            );
            Err(AppError::corrupt_db())
        }
        Err(error) => Err(error.into()),
    }
}

fn ensure_integrity(connection: &Connection) -> Result<(), AppError> {
    let integrity: String = connection.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if integrity != "ok" {
        eprintln!("integrity_check: {integrity}");
        return Err(AppError::corrupt_db());
    }
    Ok(())
}
