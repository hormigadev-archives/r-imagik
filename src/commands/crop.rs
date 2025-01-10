use crate::utils;
use image::GenericImageView;
use std::path::Path;

pub fn crop(image_path: &str, x: u32, y: u32, width: u32, height: u32, name: Option<&str>) {
    let img = match image::open(&Path::new(image_path)) {
        Ok(img) => img,
        Err(e) => {
            match e {
                image::ImageError::Unsupported(_) | image::ImageError::Decoding(_) => {
                    utils::error("La imagen tiene una extensión pero su contenido es de un formato diferente", Some(e));
                }
                _ => {
                    utils::error("No se pudo abrir la imagen:", Some(e));
                }
            };
            return;
        }
    };

    let (img_width, img_height) = img.dimensions();

    if x >= img_width || y >= img_height {
        utils::error::<&str>(
            "Las coordenadas x o y superan el tamaño de la imagen original",
            None,
        );
    }

    if x + width > img_width || y + height > img_height {
        utils::error::<&str>(
            "Las dimensiones del recorte superan el tamaño de la imagen original",
            None,
        );
    }

    let cropped = img.crop_imm(x, y, width, height);

    let output_path = match name {
        Some(name) => name.to_string(),
        None => {
            let extension = Path::new(image_path)
                .extension()
                .unwrap_or_default()
                .to_str()
                .unwrap_or("png");
            format!("crop.{}", extension)
        }
    };

    if let Err(e) = cropped.save(&Path::new(&output_path)) {
        utils::error("No se pudo guardar la imagen recortada", Some(e));
    } else {
        utils::log(&format!(
            "La imagen ha sido recortada correctamente y guardada en: {}",
            output_path
        ));
    }
}
