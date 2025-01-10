use crate::utils;
use chrono::{DateTime, Datelike};
use colored::*;
use image::GenericImageView;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

pub fn info(image_path: &str) {
    let path = Path::new(image_path);

    if !path.exists() {
        utils::error::<&str>("El archivo no existe", None);
        return;
    }

    let metadata = match fs::metadata(path) {
        Ok(meta) => meta,
        Err(e) => {
            utils::error("No se pudo obtener los metadatos del archivo", Some(e));
            return;
        }
    };

    let created = match metadata.created() {
        Ok(time) => time,
        Err(e) => {
            utils::error(
                "No se pudo obtener la fecha de creación del archivo",
                Some(e),
            );
            return;
        }
    };

    let modified = match metadata.modified() {
        Ok(time) => time,
        Err(e) => {
            utils::error(
                "No se pudo obtener la fecha de modificación del archivo",
                Some(e),
            );
            return;
        }
    };

    let img = match image::open(path) {
        Ok(img) => img,
        Err(e) => {
            utils::error("No se pudo abrir la imagen", Some(e));
            return;
        }
    };

    let (width, height) = img.dimensions();

    let format = match image::guess_format(&fs::read(path).unwrap()) {
        Ok(fmt) => fmt,
        Err(e) => {
            utils::error("No se pudo determinar el formato de la imagen", Some(e));
            return;
        }
    };

    let created_time = match created.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(dur) => dur.as_secs(),
        Err(e) => {
            utils::error("No se pudo convertir la fecha de creación", Some(e));
            return;
        }
    };

    let modified_time = match modified.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(dur) => dur.as_secs(),
        Err(e) => {
            utils::error("No se pudo convertir la fecha de modificación", Some(e));
            return;
        }
    };
    let l = "[+]".yellow();

    let created_time = DateTime::from_timestamp(created_time as i64, 0).unwrap();
    let modified_time = DateTime::from_timestamp(modified_time as i64, 0).unwrap();

    let created = format!(
        "{:02}/{:02}/{:04}",
        created_time.day0(),
        created_time.month(),
        created_time.year()
    );
    let modified = format!(
        "{:02}/{:02}/{:04}",
        modified_time.day(),
        modified_time.month(),
        modified_time.year()
    );

    utils::log(&format!("{} - Formato de imagen: {:?}", l, format));
    utils::log(&format!("{} - Ancho: {}", l, width));
    utils::log(&format!("{} - Altura: {}", l, height));
    utils::log(&format!("{} - Fecha de creación: {}", l, created));
    utils::log(&format!("{} - Fecha de modificación: {}", l, modified));
}
