pub mod cli {
    pub fn get_options() -> Vec<(
        &'static str,
        &'static str,
        Vec<(&'static str, char, bool, bool)>,
    )> {
        const REQUIRED: bool = true;
        // const OPTIONAL: bool = false;
        const TAKES: bool = true;
        // const NOTAKES: bool = false;

        vec![
            (
                "crop",
                "Este comando permite cortar una imagen a las dimensiones especificadas",
                vec![
                    ("image", 'i', REQUIRED, TAKES),
                    ("xposition", 'x', REQUIRED, TAKES),
                    ("yposition", 'y', REQUIRED, TAKES),
                    ("width", 'w', REQUIRED, TAKES),
                    ("height", 'h', REQUIRED, TAKES),
                    ("output", 'o', REQUIRED, TAKES),
                ],
            ),
            (
                "format",
                "Este comando permite obtener el formato de una imagen",
                vec![("image", 'i', REQUIRED, TAKES)],
            ),
            (
                "resize",
                "Este comando permite redimensionar una imagen a las dimensiones especificadas",
                vec![
                    ("image", 'i', REQUIRED, TAKES),
                    ("width", 'w', REQUIRED, TAKES),
                    ("height", 'h', REQUIRED, TAKES),
                    ("output", 'o', REQUIRED, TAKES),
                ],
            ),
            (
                "supported",
                "Este comando permite obtener los formatos de imagen soportados",
                vec![],
            ),
            (
                "convert",
                "Este comando permite convertir una imagen de un formato a otro",
                vec![
                    ("input", 'i', REQUIRED, TAKES),
                    ("output", 'o', REQUIRED, TAKES),
                    ("input-format", 'f', REQUIRED, TAKES),
                    ("output-format", 'F', REQUIRED, TAKES),
                ],
            ),
            (
                "info",
                "Este comando permite obtener información de una imagen",
                vec![("image", 'i', REQUIRED, TAKES)],
            ),
        ]
    }
    pub fn get_supported_formats() -> [&'static str; 8] {
        ["PNG", "JPEG", "JPG", "WEBP", "PNM", "TGA", "BMP", "ICO"]
    }
}
