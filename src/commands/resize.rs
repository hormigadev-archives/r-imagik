use crate::utils;
use image::imageops::FilterType;
use std::path::Path;

pub fn resize(image_path: &str, width: u32, height: u32, output_path: Option<&str>) {
    if width > 10000 || height > 10000 {
        utils::error::<&str>(
            "El tamaño máximo permitido para redimensionar es de 10000x10000.",
            None,
        );
    }

    let img = image::open(image_path);
    let img = match img {
        Ok(img) => img,
        Err(e) => {
            utils::error("Error al abrir la imagen:", Some(e));
            return;
        }
    };

    let resized_img = img.resize(width, height, FilterType::Lanczos3);

    let output_path = match output_path {
        Some(path) => path.to_string(),
        None => {
            let original_path = Path::new(image_path);
            let extension = original_path
                .extension()
                .unwrap_or_default()
                .to_str()
                .unwrap_or("");
            format!("resized.{}", extension)
        }
    };

    if let Err(e) = resized_img.save(&output_path) {
        utils::error("Error al guardar imagen:", Some(e));
    }

    utils::log("La imagen ha sido redimensionada correctamente");
}
