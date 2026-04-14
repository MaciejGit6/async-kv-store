use dashmap::DashMap;
use std::sync::Arc;


type SharedDb = Arc<DashMap<String, String>>;

struct Server {
    db: SharedDb,
}

enum Command {
    Get(String),
    Set(String, String),
    Delete(String),
}

impl Server {
    fn handle_command(&self, cmd: Command) -> Option<String> {
        match cmd {
            Command::Set(key, value) => {
                self.db.insert(key, value);
                Some("OK".to_string())
            }
            Command::Get(key) => {
                // Get the value if it exists, otherwise return a message
                self.db.get(&key).map(|v| v.value().clone())
            }
            Command::Delete(key) => {
                self.db.remove(&key);
                Some("Key deleted".to_string())
            }
        }
    }
}

#[tokio::main]
async fn main() {
    
    let db: SharedDb = Arc::new(DashMap::new());

    println!("KV Store initialized. Ready for Phase 2...");
}