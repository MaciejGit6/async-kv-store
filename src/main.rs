use dashmap::DashMap;
use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};

type SharedDb = Arc<DashMap<String, String>>;



enum Command {
    Get(String),
    Set(String, String),
    Delete(String),
}

struct Server {
    db: SharedDb,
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
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    
    let db: SharedDb = Arc::new(DashMap::new());
    let server = Arc::new(Server { db });

    
    let addr = "127.0.0.1:6379"; 
    let listener = TcpListener::bind(addr).await?;
    println!("VeloKV listening on {}", addr);

    loop {
        
        let (socket, _) = listener.accept().await?;
        
        
        let server_handle = Arc::clone(&server);

        
        tokio::spawn(async move {
            if let Err(e) = handle_connection(socket, server_handle).await {
                eprintln!("Error handling connection: {}", e);
            }
        });
    }
}


async fn handle_connection(mut socket: TcpStream, server: Arc<Server>) -> Result<(), Box<dyn std::error::Error>> {
    println!("New client connected!");
    Ok(())
}