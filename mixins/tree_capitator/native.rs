use super::runtime::{collect_tree_logs, is_axe_item, is_log_block, BlockPos};

pub fn on_block_broken(
    x: i32,
    y: i32,
    z: i32,
    block_id: &str,
    held_item_id: &str,
    mut read_block: impl FnMut(BlockPos) -> Option<String>,
    mut break_block: impl FnMut(BlockPos),
) -> usize {
    if !is_axe_item(held_item_id) || !is_log_block(block_id) {
        return 0;
    }

    let origin = BlockPos { x, y, z };
    let logs = collect_tree_logs(origin, 32, 128, &mut read_block);

    let mut broken = 0;
    for pos in logs {
        if pos.x == origin.x && pos.y == origin.y && pos.z == origin.z {
            continue;
        }
        break_block(pos);
        broken += 1;
    }
    broken
}
