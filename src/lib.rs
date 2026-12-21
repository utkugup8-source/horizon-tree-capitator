#[path = "../mixins/tree_capitator/runtime.rs"]
mod runtime;

#[path = "../mixins/tree_capitator/native.rs"]
mod native;

#[no_mangle]
pub extern "C" fn horizon_mod_init() -> i32 {
    native::init_hook();
    0
}

#[no_mangle]
pub extern "C" fn horizon_on_block_broken(
    x: i32,
    y: i32,
    z: i32,
    block_id_ptr: *const u8,
    block_id_len: usize,
    item_id_ptr: *const u8,
    item_id_len: usize,
) -> i32 {
    let block_id = unsafe { read_str(block_id_ptr, block_id_len) };
    let item_id = unsafe { read_str(item_id_ptr, item_id_len) };
    native::handle_break(x, y, z, block_id, item_id) as i32
}

unsafe fn read_str<'a>(ptr: *const u8, len: usize) -> &'a str {
    if ptr.is_null() || len == 0 {
        return "";
    }
    let slice = std::slice::from_raw_parts(ptr, len);
    std::str::from_utf8(slice).unwrap_or("")
}
