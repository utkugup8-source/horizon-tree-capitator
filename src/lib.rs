#[path = "../mixins/tree_capitator/runtime.rs"]
mod runtime;

#[path = "../mixins/tree_capitator/native.rs"]
mod native;

#[no_mangle]
pub extern "C" fn horizon_mod_init() -> i32 {
    let _ = native::on_block_broken(
        0,
        64,
        0,
        "minecraft:oak_log",
        "minecraft:iron_axe",
        |_| None,
        |_| {},
    );
    0
}
