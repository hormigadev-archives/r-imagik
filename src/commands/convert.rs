use crate::utils;
use image::{self, GenericImageView, ImageFormat};
use std::fs::File;
use std::io::{BufReader, Write};
use webp::{Encoder, PixelLayout};

pub mod convert {
    use super::*;

    pub fn convert_image(
        input_path: &str,
        output_path: &str,
        input_format: ImageFormat,
        output_format: ImageFormat,
    ) {
        let input_file = match File::open(input_path) {
            Ok(file) => file,
            Err(e) => {
                utils::error("Error al abrir el archivo de entrada", Some(e));
                return;
            }
        };

        let reader = BufReader::new(input_file);

        let mut image = match image::load(reader, input_format) {
            Ok(img) => img,
            Err(e) => {
                utils::error("Error al decodificar la imagen", Some(e));
                return;
            }
        };

        if output_format == ImageFormat::Ico {
            let (width, height) = image.dimensions();
            let new_size = if width > 256 || height > 256 {
                256
            } else if width < 16 || height < 16 {
                16
            } else {
                std::cmp::max(width, height)
            };

            if new_size != width || new_size != height {
                image =
                    image.resize_exact(new_size, new_size, image::imageops::FilterType::Lanczos3);
            }
        }

        let mut output_file = match File::create(output_path) {
            Ok(file) => file,
            Err(e) => {
                utils::error("Error al crear el archivo de salida", Some(e));
                return;
            }
        };

        if output_format == ImageFormat::WebP {
            let (width, height) = image.dimensions();
            let rgba = image.to_rgba8();
            let encoder = Encoder::new(&rgba, PixelLayout::Rgba, width as u32, height as u32);
            let webp_data = encoder.encode(90.0); // Calidad al 90%

            if let Err(e) = output_file.write_all(&webp_data) {
                utils::error("Error al escribir la imagen WebP", Some(e));
                return;
            }
        } else {
            if let Err(e) = image.write_to(&mut output_file, output_format) {
                utils::error("Error al codificar la imagen", Some(e));
                return;
            }
        }

        utils::log("Imagen convertida exitosamente");
    }

    pub fn get_image_format(format_name: &str) -> ImageFormat {
        match format_name.to_lowercase().as_str() {
            "png" => ImageFormat::Png,
            "jpeg" | "jpg" => ImageFormat::Jpeg,
            "bmp" => ImageFormat::Bmp,
            "ico" => ImageFormat::Ico,
            "webp" => ImageFormat::WebP,
            "pnm" => ImageFormat::Pnm,
            "tga" => ImageFormat::Tga,
            _ => {
                utils::error::<&str>("Formato de imagen no soportado", None);
                panic!("Formato de imagen no soportado");
            }
        }
    }
}
