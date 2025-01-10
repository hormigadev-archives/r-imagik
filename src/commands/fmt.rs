use crate::utils;
use colored::*;
use image::io::Reader as ImageReader;
use std::path::Path;

pub fn fmt(image_path: &str) {
    let path = Path::new(image_path);
    let img = ImageReader::open(path);

    match img {
        Ok(reader) => match reader.with_guessed_format() {
            Ok(format) => match format.format() {
                Some(f) => println!("{}: {:?}", "Formato de imagen".green(), f),
                None => {
                    utils::error(
                        "No se pudo determinar el formato de la imagen:",
                        Some("Formato desconocido"),
                    );
                }
            },
            Err(e) => {
                utils::error("Error al obtener el formato de la imagen:", Some(e));
            }
        },
        Err(e) => {
            utils::error("Error al abrir la imagen:", Some(e));
        }
    }
}
