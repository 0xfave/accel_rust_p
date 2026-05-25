use std::marker::PhantomData;

use borsh::{BorshSerialize, BorshDeserialize};
use wincode::{SchemaWrite, SchemaRead, config::DefaultConfig};
use serde::{Serialize, Deserialize};

// ── Serializer Trait ──────────────────────────────────────────────────────────

pub trait Serializer<T> {
    fn to_bytes(value: &T) -> Result<Vec<u8>, Box<dyn std::error::Error>>;
    fn from_bytes(bytes: &[u8]) -> Result<T, Box<dyn std::error::Error>>;
}

// ── Borsh Serializer ──────────────────────────────────────────────────────────

pub struct Borsh;

impl<T: BorshSerialize + BorshDeserialize> Serializer<T> for Borsh {
    fn to_bytes(value: &T) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        Ok(borsh::to_vec(value)?)
    }

    fn from_bytes(bytes: &[u8]) -> Result<T, Box<dyn std::error::Error>> {
        Ok(borsh::from_slice(bytes)?)
    }
}

// ── Wincode Serializer ────────────────────────────────────────────────────────

pub struct Wincode;

impl<T: SchemaWrite<DefaultConfig, Src = T> + for<'de> SchemaRead<'de, DefaultConfig, Dst = T>> Serializer<T> for Wincode {
    fn to_bytes(value: &T) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        Ok(wincode::serialize(value)?)
    }

    fn from_bytes(bytes: &[u8]) -> Result<T, Box<dyn std::error::Error>> {
        Ok(wincode::deserialize(bytes)?)
    }
}

// ── Json Serializer ───────────────────────────────────────────────────────────

pub struct Json;

impl<T: Serialize + serde::de::DeserializeOwned> Serializer<T> for Json {
    fn to_bytes(value: &T) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        Ok(serde_json::to_vec(value)?)
    }

    fn from_bytes(bytes: &[u8]) -> Result<T, Box<dyn std::error::Error>> {
        Ok(serde_json::from_slice(bytes)?)
    }
}

// ── Generic Storage Container ─────────────────────────────────────────────────

pub struct Storage<T, S> {
    data: Option<Vec<u8>>,
    serializer: S,
    _phantom: PhantomData<T>,
}

impl<T, S> Storage<T, S> {
    pub fn new(serializer: S) -> Self {
        Storage {
            data: None,
            serializer,
            _phantom: PhantomData,
        }
    }

    pub fn has_data(&self) -> bool {
        self.data.is_some()
    }
}

impl<T, S: Serializer<T>> Storage<T, S> {
    pub fn save(&mut self, value: &T) -> Result<(), Box<dyn std::error::Error>> {
        let bytes = S::to_bytes(value)?;
        self.data = Some(bytes);
        Ok(())
    }

    pub fn load(&self) -> Result<T, Box<dyn std::error::Error>> {
        let bytes = self.data.as_ref().ok_or("No data stored")?;
        S::from_bytes(bytes)
    }
}

// ── Test Data Type ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, BorshSerialize, BorshDeserialize, SchemaWrite, SchemaRead, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    pub age: u32,
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn test_person() -> Person {
        Person {
            name: "André".to_string(),
            age: 30,
        }
    }

    #[test]
    fn test_borsh() {
        let person = test_person();
        let mut storage: Storage<Person, Borsh> = Storage::new(Borsh);
        storage.save(&person).unwrap();
        assert!(storage.has_data());
        assert_eq!(person, storage.load().unwrap());
    }

    #[test]
    fn test_wincode() {
        let person = test_person();
        let mut storage: Storage<Person, Wincode> = Storage::new(Wincode);
        storage.save(&person).unwrap();
        assert!(storage.has_data());
        assert_eq!(person, storage.load().unwrap());
    }

    #[test]
    fn test_json() {
        let person = test_person();
        let mut storage: Storage<Person, Json> = Storage::new(Json);
        storage.save(&person).unwrap();
        assert!(storage.has_data());
        assert_eq!(person, storage.load().unwrap());
    }

    #[test]
    fn test_no_data() {
        let storage: Storage<Person, Borsh> = Storage::new(Borsh);
        assert!(!storage.has_data());
        assert!(storage.load().is_err());
    }
}

// ── Demo ──────────────────────────────────────────────────────────────────────

fn main() {
    let person = Person {
        name: "André".to_string(),
        age: 30,
    };

    let mut borsh_storage = Storage::new(Borsh);
    borsh_storage.save(&person).unwrap();
    let loaded: Person = borsh_storage.load().unwrap();
    println!("Loaded: {:?}", loaded);
}
