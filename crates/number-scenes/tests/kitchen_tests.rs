use naga::front::wgsl;
use naga::valid::{Capabilities, ValidationFlags, Validator};

fn validate_wgsl(name: &str, src: &str) {
    let module = wgsl::parse_str(src)
        .unwrap_or_else(|err| panic!("WGSL parse failed for {name}: {}", err.emit_to_string(src)));
    let mut validator = Validator::new(ValidationFlags::all(), Capabilities::empty());
    validator
        .validate(&module)
        .unwrap_or_else(|err| panic!("WGSL validation failed for {name}: {err}"));
}

#[test]
fn all_kitchen_wgsl_shaders_parse_and_validate() {
    validate_wgsl(
        "kitchen_table.wgsl",
        include_str!("../src/kitchen_table.wgsl"),
    );
    validate_wgsl(
        "kitchen_plate.wgsl",
        include_str!("../src/kitchen_plate.wgsl"),
    );
    validate_wgsl(
        "kitchen_apple.wgsl",
        include_str!("../src/kitchen_apple.wgsl"),
    );
}
