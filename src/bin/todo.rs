use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use borsh::{BorshDeserialize, BorshSerialize};

// ── Generic Queue ─────────────────────────────────────────────────

pub struct Queue<T> {
    items: VecDeque<T>,
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        Queue {
            items: VecDeque::new(),
        }
    }

    pub fn enqueue(&mut self, item: T) {
        self.items.push_back(item);
    }

    pub fn dequeue(&mut self) -> Option<T> {
        self.items.pop_front()
    }

    pub fn peek(&self) -> Option<&T> {
        self.items.front()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn items(&self) -> &VecDeque<T> {
        &self.items
    }
}

impl<T: BorshSerialize> BorshSerialize for Queue<T> {
    fn serialize<W: std::io::Write>(&self, writer: &mut W) -> std::io::Result<()> {
        let len = self.items.len() as u64;
        BorshSerialize::serialize(&len, writer)?;
        for item in &self.items {
            BorshSerialize::serialize(item, writer)?;
        }
        Ok(())
    }
}

impl<T: BorshDeserialize> BorshDeserialize for Queue<T> {
    fn deserialize_reader<R: std::io::Read>(reader: &mut R) -> std::io::Result<Self> {
        let len: u64 = BorshDeserialize::deserialize_reader(reader)?;
        let mut items = VecDeque::new();
        for _ in 0..len {
            let item = BorshDeserialize::deserialize_reader(reader)?;
            items.push_back(item);
        }
        Ok(Queue { items })
    }
}

// ── Todo Data ─────────────────────────────────────────────────────

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub struct Todo {
    id: u64,
    description: String,
    created_at: u64,
}

impl Todo {
    pub fn new(id: u64, description: String) -> Self {
        let created_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Todo {
            id,
            description,
            created_at,
        }
    }
}

// ── Persistence ───────────────────────────────────────────────────

const QUEUE_FILE: &str = "todos.bin";
const NEXT_ID_FILE: &str = "next_id.bin";

fn save_queue(path: &Path, queue: &Queue<Todo>) -> Result<(), Box<dyn std::error::Error>> {
    let bytes = borsh::to_vec(queue)?;
    fs::write(path, bytes)?;
    Ok(())
}

fn load_queue(path: &Path) -> Result<Queue<Todo>, Box<dyn std::error::Error>> {
    let bytes = fs::read(path)?;
    Ok(borsh::from_slice(&bytes)?)
}

fn load_next_id() -> u64 {
    fs::read(NEXT_ID_FILE)
        .ok()
        .and_then(|bytes| borsh::from_slice(&bytes).ok())
        .unwrap_or(1)
}

fn save_next_id(id: u64) {
    if let Ok(bytes) = borsh::to_vec(&id) {
        let _ = fs::write(NEXT_ID_FILE, bytes);
    }
}

// ── CLI ───────────────────────────────────────────────────────────

fn print_usage() {
    eprintln!("Usage:");
    eprintln!("  todo add \"<description>\"    Add a new task");
    eprintln!("  todo list                   List all pending tasks");
    eprintln!("  todo done                   Complete the oldest task");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        print_usage();
        return;
    }

    let mut queue: Queue<Todo> = load_queue(Path::new(QUEUE_FILE)).unwrap_or_else(|_| Queue::new());
    let mut next_id = load_next_id();

    match args[1].as_str() {
        "add" => {
            if args.len() < 3 {
                eprintln!("Error: missing description");
                print_usage();
                return;
            }
            let description = args[2..].join(" ");
            let todo = Todo::new(next_id, description);
            queue.enqueue(todo);
            next_id += 1;
            save_next_id(next_id);
            if let Err(e) = save_queue(Path::new(QUEUE_FILE), &queue) {
                eprintln!("Error saving: {}", e);
            }
            println!("Added task #{}", next_id - 1);
        }
        "list" => {
            if queue.is_empty() {
                println!("No pending tasks.");
                return;
            }
            for (i, todo) in queue.items().iter().enumerate() {
                println!(
                    "{}. #{} | {} (added at unix time {})",
                    i + 1,
                    todo.id,
                    todo.description,
                    todo.created_at
                );
            }
        }
        "done" => match queue.dequeue() {
            Some(todo) => {
                if let Err(e) = save_queue(Path::new(QUEUE_FILE), &queue) {
                    eprintln!("Error saving: {}", e);
                }
                println!("Completed: #{} - {}", todo.id, todo.description);
            }
            None => {
                println!("No pending tasks.");
            }
        },
        _ => {
            eprintln!("Error: unknown command '{}'", args[1]);
            print_usage();
        }
    }
}
