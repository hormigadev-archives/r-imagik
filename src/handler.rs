use crate::commands;
use crate::utils;
use clap::ArgMatches;

pub fn execute(matches: ArgMatches) {
    match matches.subcommand() {
        Some(("crop", sub_matches)) => {
            let image = sub_matches.value_of("image").unwrap();
            let x = sub_matches
                .value_of("xposition")
                .unwrap()
                .parse::<u32>()
                .unwrap();
            let y = sub_matches
                .value_of("yposition")
                .unwrap()
                .parse::<u32>()
                .unwrap();
            let width = sub_matches
                .value_of("width")
                .unwrap()
                .parse::<u32>()
                .unwrap();
            let height = sub_matches
                .value_of("height")
                .unwrap()
                .parse::<u32>()
                .unwrap();
            let output = sub_matches.value_of("output");

            commands::crop(image, x, y, width, height, output);
        }
        Some(("format", sub_matches)) => {
            let image = sub_matches.value_of("image").unwrap();
            commands::fmt(image);
        }
        Some(("resize", sub_matches)) => {
            let image = sub_matches.value_of("image").unwrap();
            let width = sub_matches
                .value_of("width")
                .unwrap()
                .parse::<u32>()
                .unwrap();
            let height = sub_matches
                .value_of("height")
                .unwrap()
                .parse::<u32>()
                .unwrap();
            let output = sub_matches.value_of("output");

            commands::resize(image, width, height, output);
        }
        Some(("supported", _)) => {
            commands::supported();
        }
        Some(("convert", sub_matches)) => {
            let input_path = sub_matches.value_of("input").unwrap();
            let output_path = sub_matches.value_of("output").unwrap();
            let input_format = sub_matches.value_of("input-format").unwrap().to_lowercase();
            let input_format = commands::cnvert::get_image_format(input_format.as_str());
            let output_format = sub_matches
                .value_of("output-format")
                .unwrap()
                .to_lowercase();
            let output_format = commands::cnvert::get_image_format(output_format.as_str());

            commands::convert_image(input_path, output_path, input_format, output_format);
        }
        Some(("info", sub_matches)) => {
            let image = sub_matches.value_of("image").unwrap();
            commands::info(image);
        }
        _ => {
            utils::error(
                "Comando desconocido o no soportado",
                Some("Ejecuta 'r-imagik --help' para obtener ayuda"),
            );
        }
    }
}
