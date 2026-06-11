use heapless::Vec;
use spin::Mutex;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NodeKind {
    LocalEdge,
    H100Cluster,
}

#[derive(Debug, Clone, Copy)]
pub struct ComputeNode {
    pub id: u32,
    pub kind: NodeKind,
    pub capacity: usize,
    pub active_load: usize,
}

pub struct AgniRouter {
    pub nodes: Vec<ComputeNode, 16>, // Max 16 nodes for sovereign efficiency
}

impl AgniRouter {
    pub const fn new() -> Self {
        Self {
            nodes: Vec::new(),
        }
    }

    pub fn register_node(&mut self, node: ComputeNode) -> Result<(), &'static str> {
        self.nodes.push(node).map_err(|_| "AGNI_ROUTER: Node registry full.")
    }

    pub fn balance_load(&mut self, task_weight: usize) -> Option<u32> {
        // 🔱 SOVEREIGN LOAD BALANCING (Least Connections)
        // Strictly zero-allocation and bounded latency
        let mut best_index: Option<usize> = None;
        
        for (i, node) in self.nodes.iter().enumerate() {
            if node.active_load + task_weight <= node.capacity {
                match best_index {
                    Some(idx) => {
                        if node.active_load < self.nodes[idx].active_load {
                            best_index = Some(i);
                        }
                    }
                    None => {
                        best_index = Some(i);
                    }
                }
            }
        }

        if let Some(idx) = best_index {
            self.nodes[idx].active_load += task_weight;
            let node_id = self.nodes[idx].id;
            crate::vak_println!("AGNI-PRAVAHA: Routed task (weight {}) to Node {}", task_weight, node_id);
            Some(node_id)
        } else {
            crate::vak_println!("AGNI-PRAVAHA: [WARNING] No nodes available for weight {}", task_weight);
            None
        }
    }

    pub fn dispatch_task(&mut self, task_weight: usize, julia_script: Option<&[u8]>) -> Result<(), &'static str> {
        if let Some(node_id) = self.balance_load(task_weight) {
            // Find node kind
            let node = self.nodes.iter().find(|n| n.id == node_id).ok_or("NODE_LOST")?;
            
            if node.kind == NodeKind::H100Cluster {
                if let Some(script) = julia_script {
                    if let Some(ref mut link) = *super::vayu_link::LINK.lock() {
                        link.send_julia_task(script)?;
                    } else {
                        return Err("VAJRA-VAYU: Link not initialized.");
                    }
                }
            } else {
                crate::vak_println!("AGNI-PRAVAHA: Executing task locally on Node {}.", node_id);
                // [LORE] Local execution occurs within the Akasha-Ether context.
            }
            Ok(())
        } else {
            Err("AGNI-PRAVAHA: Resource exhaustion.")
        }
    }
}

pub static ROUTER: Mutex<AgniRouter> = Mutex::new(AgniRouter::new());

pub fn init() {
    let mut router = ROUTER.lock();
    
    // 🔱 Localized 128GB RAM Edge Node (Zen 2)
    let _ = router.register_node(ComputeNode {
        id: 1,
        kind: NodeKind::LocalEdge,
        capacity: 128000, 
        active_load: 0,
    });
    
    // 🔱 External H100 Julia Cluster
    let _ = router.register_node(ComputeNode {
        id: 108,
        kind: NodeKind::H100Cluster,
        capacity: 999999, 
        active_load: 0,
    });
    
    crate::vak_println!("AGNI-PRAVAHA: Router initialized at 108Hz.");
}
