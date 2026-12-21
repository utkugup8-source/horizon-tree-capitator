use super::runtime::{collect_tree_logs, is_axe_item, is_log_block, BlockPos};

extern "C" {
    // Veinminer'daki gerçek Horizon dünya/kırma sembolü ile eşleşmesi gerekir
    fn horizon_read_block_at(x: i32, y: i32, z: i32, out_ptr: *mut u8, out_cap: usize) -> usize;
    fn horizon_break_block_at(x: i32, y: i32, z: i32) -> i32;
}

pub fn init_hook() {}

fn read_block_from_world(pos: BlockPos) -> Option<String> {
    let mut buf = [0u8; 128];
    let len = unsafe { horizon_read_block_at(pos.x, pos.y, pos.z, buf.as_mut_ptr(), buf.len()) };
    if len == 0 {
        return None;
    }
    let n = len.min(buf.len());
    std::str::from_utf8(&buf[..n]).ok().map(|s| s.to_string())
}

pub fn handle_break(x: i32, y: i32, z: i32, block_id: &str, held_item_id: &str) -> usize {
    if !is_axe_item(held_item_id) || !is_log_block(block_id) {
        return 0;
    }

    let origin = BlockPos { x, y, z };
    let logs = collect_tree_logs(origin, 32, 128, read_block_from_world);

    let mut broken = 0;
    for pos in logs {
        if pos.x == origin.x && pos.y == origin.y && pos.z == origin.z {
            continue;
        }
        let rc = unsafe { horizon_break_block_at(pos.x, pos.y, pos.z) };
        if rc == 0 {
            broken += 1;
        }
    }
    broken
}
