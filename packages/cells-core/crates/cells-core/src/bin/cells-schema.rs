//! Writes the cells core's declarations as a schema, in the shape of the
//! current core's (`packages/static-assets/src/schema.ts`): one element
//! per tag, with the attributes it accepts and the props a reference
//! reads (#2956).
//!
//! Usage: `cells-schema [<path>]`, to the file or to standard output.

fn main() {
    let json = serde_json::to_string_pretty(&cells_core::components::schema())
        .expect("the schema is JSON");
    match std::env::args().nth(1) {
        Some(path) => {
            if let Some(dir) = std::path::Path::new(&path).parent() {
                std::fs::create_dir_all(dir).expect("the schema's directory");
            }
            std::fs::write(&path, json + "\n").expect("the schema written");
        }
        None => println!("{json}"),
    }
}
