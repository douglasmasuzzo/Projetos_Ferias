use std::error::Error;
use std::fs;
use std::path::Path;

use rusqlite::Connection;

const DATABASE_PATH: &str = "data/pulselab.db";

pub fn open_database() -> Result<Connection, Box<dyn Error>> {
    let database_path = Path::new(DATABASE_PATH);

    if let Some(parent) = database_path.parent() {
        fs::create_dir_all(parent)?;
    } // cria o diretório caso não existir

    let connection = Connection::open(database_path)?; // abre a conexão com o banco ou cria um novo arquivo

    connection.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA busy_timeout = 5000; ",
    )?; // habilita a verificação de chaves estrangeiras
    Ok(connection)
}
