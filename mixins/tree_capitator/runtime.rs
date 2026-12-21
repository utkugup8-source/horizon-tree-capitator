#[derive(Clone, Copy, Debug)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

pub fn is_log_block(block_id: &str) -> bool {
    block_id.ends_with("_log")
        || block_id.ends_with("_stem")
        || block_id.ends_with("_wood")
        || block_id.ends_with("_hyphae")
}

pub fn is_axe_item(item_id: &str) -> bool {
    item_id.ends_with("_axe")
}

pub fn collect_tree_logs(
    origin: BlockPos,
    max_height: i32,
    max_blocks: usize,
    mut read_block: impl FnMut(BlockPos) -> Option<String>,
) -> Vec<BlockPos> {
    let mut visited = Vec::new();
    let mut queue = vec![origin];

    while let Some(pos) = queue.pop() {
        if visited.len() >= max_blocks {
            break;
        }
        if (pos.y - origin.y).abs() > max_height {
            continue;
        }
        if visited.iter().any(|p: &BlockPos| p.x == pos.x && p.y == pos.y && p.z == pos.z) {
            continue;
        }

        let Some(block_id) = read_block(pos) else {
            continue;
        };
        if !is_log_block(&block_id) {
            continue;
        }

        visited.push(pos);

        for dy in 0..=1 {
            for dx in -1..=1 {
                for dz in -1..=1 {
                    if dx == 0 && dy == 0 && dz == 0 {
                        continue;
                    }
                    queue.push(BlockPos {
                        x: pos.x + dx,
                        y: pos.y + dy,
                        z: pos.z + dz,
                    });
                }
            }
        }
    }

    visited
}
