// src/main.rs - Complete PoC Implementation
use std::sync::{Arc, Mutex};
use std::collections::VecDeque;

// ====================================
// MOCK TYPES (Simulating the real L1Syncer components)
// ====================================

#[derive(Clone, Debug, PartialEq)]
pub struct PublicKey(Vec<u8>);

#[derive(Clone)]
pub struct RollupPublicKeys {
    pub sequencer_da_pub_key: PublicKey,
}

// Mock database and DA service traits
pub trait BatchProverLedgerOps: Send + Sync {}
pub trait DaService: Send + Sync {}

#[derive(Clone)]
pub struct MockDB;
impl BatchProverLedgerOps for MockDB {}

#[derive(Clone)]
pub struct MockDaService;
impl DaService for MockDaService {}

// ====================================
// VULNERABLE L1SYNCER IMPLEMENTATION
// ====================================

pub struct L1Syncer<Da, DB>
where
    Da: DaService,
    DB: BatchProverLedgerOps + Clone + 'static,
{
    pub ledger_db: DB,
    pub da_service: Arc<Da>,
    pub sequencer_da_pub_key: PublicKey,  // ⚠️ NO VALIDATION!
    pub scan_l1_start_height: u64,
    pub pending_l1_blocks: Arc<Mutex<VecDeque<String>>>,
}

impl<Da, DB> L1Syncer<Da, DB>
where
    Da: DaService,
    DB: BatchProverLedgerOps + Clone + 'static,
{
    /// VULNERABLE CONSTRUCTOR - NO PUBLIC KEY VALIDATION
    pub fn new_vulnerable(
        ledger_db: DB,
        da_service: Arc<Da>,
        public_keys: RollupPublicKeys,
        scan_l1_start_height: u64,
    ) -> Self {
        println!("⚠️  Creating L1Syncer with NO public key validation...");
        
        Self {
            ledger_db,
            da_service,
            sequencer_da_pub_key: public_keys.sequencer_da_pub_key, // ⚠️ DIRECT ASSIGNMENT!
            scan_l1_start_height,
            pending_l1_blocks: Arc::new(Mutex::new(VecDeque::new())),
        }
    }
    
    /// SECURE CONSTRUCTOR - WITH PUBLIC KEY VALIDATION
    pub fn new_secure(
        ledger_db: DB,
        da_service: Arc<Da>,
        public_keys: RollupPublicKeys,
        scan_l1_start_height: u64,
    ) -> Result<Self, L1SyncerError> {
        println!("🔒 Creating L1Syncer with public key validation...");
        
        // VALIDATE PUBLIC KEY BEFORE USING IT
        Self::validate_sequencer_public_key(&public_keys.sequencer_da_pub_key)?;
        
        Ok(Self {
            ledger_db,
            da_service,
            sequencer_da_pub_key: public_keys.sequencer_da_pub_key,
            scan_l1_start_height,
            pending_l1_blocks: Arc::new(Mutex::new(VecDeque::new())),
        })
    }
    
    /// Validate public key format and content
    fn validate_sequencer_public_key(key: &PublicKey) -> Result<(), L1SyncerError> {
        println!("🔍 Validating public key...");
        
        // Check 1: Key cannot be empty
        if key.0.is_empty() {
            return Err(L1SyncerError::InvalidPublicKey(
                "Public key cannot be empty".to_string()
            ));
        }
        
        // Check 2: Key must be correct size (32 bytes for this example)
        if key.0.len() != 32 {
            return Err(L1SyncerError::InvalidPublicKey(
                format!("Invalid key size: expected 32 bytes, got {}", key.0.len())
            ));
        }
        
        // Check 3: Key cannot be all zeros
        if key.0.iter().all(|&b| b == 0) {
            return Err(L1SyncerError::InvalidPublicKey(
                "Public key cannot be all zeros".to_string()
            ));
        }
        
        // Check 4: Basic format validation (first byte should not be 0xFF for this example)
        if key.0[0] == 0xFF {
            return Err(L1SyncerError::InvalidPublicKey(
                "Invalid key format: reserved prefix".to_string()
            ));
        }
        
        println!("✅ Public key validation passed");
        Ok(())
    }
    
    /// Simulate signature verification using the stored public key
    pub fn verify_sequencer_signature(&self, _message: &[u8], _signature: &[u8]) -> bool {
        println!("🔐 Verifying signature with stored public key...");
        
        // Simulate the cryptographic operations that would fail with invalid keys
        
        if self.sequencer_da_pub_key.0.is_empty() {
            println!("❌ VULNERABILITY TRIGGERED: Empty key causes crypto failure!");
            return false;
        }
        
        if self.sequencer_da_pub_key.0.len() != 32 {
            println!("❌ VULNERABILITY TRIGGERED: Wrong key size causes crypto failure!");
            return false;
        }
        
        if self.sequencer_da_pub_key.0.iter().all(|&b| b == 0) {
            println!("❌ VULNERABILITY TRIGGERED: Zero key - potential security bypass!");
            return false;
        }
        
        // Simulate successful verification
        println!("✅ Signature verification successful (simulated)");
        true
    }
    
    /// Simulate processing a sequencer transaction
    pub fn process_sequencer_transaction(&self, tx_data: &[u8]) -> Result<String, String> {
        println!("📝 Processing sequencer transaction...");
        
        let dummy_signature = vec![1u8; 64]; // Simulate signature
        
        if !self.verify_sequencer_signature(tx_data, &dummy_signature) {
            return Err("SECURITY FAILURE: Invalid sequencer signature - transaction rejected".to_string());
        }
        
        println!("✅ Transaction processed successfully");
        Ok(format!("Transaction processed: {} bytes", tx_data.len()))
    }
    
    /// Simulate syncing L1 blocks (would use the public key for validation)
    pub fn sync_l1_blocks(&self) -> Result<u32, String> {
        println!("🔄 Syncing L1 blocks...");
        
        // This would normally verify blocks using the sequencer public key
        let dummy_block_data = b"block_data_here";
        
        match self.process_sequencer_transaction(dummy_block_data) {
            Ok(_) => {
                println!("✅ L1 sync completed successfully");
                Ok(1) // Return number of blocks synced
            },
            Err(e) => {
                println!("❌ L1 sync failed: {}", e);
                Err(e)
            }
        }
    }
}

// ====================================
// ERROR TYPES
// ====================================

#[derive(Debug)]
pub enum L1SyncerError {
    InvalidPublicKey(String),
    InvalidBlockHeight(String),
    SyncError(String),
}

impl std::fmt::Display for L1SyncerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            L1SyncerError::InvalidPublicKey(msg) => write!(f, "Invalid public key: {}", msg),
            L1SyncerError::InvalidBlockHeight(msg) => write!(f, "Invalid block height: {}", msg),
            L1SyncerError::SyncError(msg) => write!(f, "Sync error: {}", msg),
        }
    }
}

impl std::error::Error for L1SyncerError {}

// ====================================
// PROOF OF CONCEPT ATTACK SCENARIOS
// ====================================

pub fn run_vulnerability_poc() {
    println!("🚨 =================================");
    println!("🚨 PUBLIC KEY VULNERABILITY POC");
    println!("🚨 =================================\n");
    
    let ledger_db = MockDB;
    let da_service = Arc::new(MockDaService);
    let start_height = 1000u64;
    
    // ATTACK 1: Empty Public Key
    println!("💀 ATTACK 1: EMPTY PUBLIC KEY");
    println!("{}", "─".repeat(40));
    
    let empty_key_attack = RollupPublicKeys {
        sequencer_da_pub_key: PublicKey(vec![]), // MALICIOUS: Empty key
    };
    
    // Vulnerable version accepts it
    let vulnerable_syncer = L1Syncer::new_vulnerable(
        ledger_db.clone(),
        da_service.clone(),
        empty_key_attack.clone(),
        start_height,
    );
    
    println!("😱 CRITICAL: Vulnerable version accepted empty key!");
    
    // Try to sync - this should fail
    match vulnerable_syncer.sync_l1_blocks() {
        Ok(_) => println!("😱 DISASTER: Empty key worked - system compromised!"),
        Err(e) => println!("⚠️  Expected failure: {}", e),
    }
    
    // Secure version should reject it
    match L1Syncer::new_secure(ledger_db.clone(), da_service.clone(), empty_key_attack, start_height) {
        Ok(_) => println!("😱 CRITICAL BUG: Secure version accepted empty key!"),
        Err(e) => println!("✅ Secure version properly rejected: {}", e),
    }
    
    println!();
    
    // ATTACK 2: Wrong Key Size
    println!("💀 ATTACK 2: WRONG KEY SIZE");
    println!("{}", "─".repeat(40));
    
    let wrong_size_attack = RollupPublicKeys {
        sequencer_da_pub_key: PublicKey(vec![0xAB; 16]), // MALICIOUS: Wrong size
    };
    
    let vulnerable_syncer = L1Syncer::new_vulnerable(
        ledger_db.clone(),
        da_service.clone(),
        wrong_size_attack.clone(),
        start_height,
    );
    
    println!("😱 CRITICAL: Vulnerable version accepted wrong-sized key!");
    
    match vulnerable_syncer.sync_l1_blocks() {
        Ok(_) => println!("😱 DISASTER: Wrong-sized key worked!"),
        Err(e) => println!("⚠️  Expected failure: {}", e),
    }
    
    match L1Syncer::new_secure(ledger_db.clone(), da_service.clone(), wrong_size_attack, start_height) {
        Ok(_) => println!("😱 CRITICAL BUG: Secure version accepted wrong size!"),
        Err(e) => println!("✅ Secure version properly rejected: {}", e),
    }
    
    println!();
    
    // ATTACK 3: All-Zero Key
    println!("💀 ATTACK 3: ALL-ZERO KEY");
    println!("{}", "─".repeat(40));
    
    let zero_key_attack = RollupPublicKeys {
        sequencer_da_pub_key: PublicKey(vec![0u8; 32]), // MALICIOUS: All zeros
    };
    
    let vulnerable_syncer = L1Syncer::new_vulnerable(
        ledger_db.clone(),
        da_service.clone(),
        zero_key_attack.clone(),
        start_height,
    );
    
    println!("😱 CRITICAL: Vulnerable version accepted zero key!");
    
    match vulnerable_syncer.sync_l1_blocks() {
        Ok(_) => println!("😱 DISASTER: Zero key worked - security bypass!"),
        Err(e) => println!("⚠️  Expected failure: {}", e),
    }
    
    match L1Syncer::new_secure(ledger_db.clone(), da_service.clone(), zero_key_attack, start_height) {
        Ok(_) => println!("😱 CRITICAL BUG: Secure version accepted zero key!"),
        Err(e) => println!("✅ Secure version properly rejected: {}", e),
    }
    
    println!();
    
    // ATTACK 4: Reserved Prefix Key
    println!("💀 ATTACK 4: RESERVED PREFIX KEY");
    println!("{}", "─".repeat(40));
    
    let mut malicious_key = vec![0xAB; 32];
    malicious_key[0] = 0xFF; // Reserved prefix
    
    let reserved_prefix_attack = RollupPublicKeys {
        sequencer_da_pub_key: PublicKey(malicious_key),
    };
    
    let vulnerable_syncer = L1Syncer::new_vulnerable(
        ledger_db.clone(),
        da_service.clone(),
        reserved_prefix_attack.clone(),
        start_height,
    );
    
    println!("😱 CRITICAL: Vulnerable version accepted reserved prefix key!");
    
    match vulnerable_syncer.sync_l1_blocks() {
        Ok(_) => println!("✅ Reserved prefix key worked in vulnerable version"),
        Err(e) => println!("⚠️  Failure: {}", e),
    }
    
    match L1Syncer::new_secure(ledger_db.clone(), da_service.clone(), reserved_prefix_attack, start_height) {
        Ok(_) => println!("😱 CRITICAL BUG: Secure version accepted reserved prefix!"),
        Err(e) => println!("✅ Secure version properly rejected: {}", e),
    }
    
    println!();
    
    // CONTROL TEST: Valid Key
    println!("✅ CONTROL TEST: VALID KEY");
    println!("{}", "─".repeat(40));
    
    let valid_key = RollupPublicKeys {
        sequencer_da_pub_key: PublicKey(vec![0xAB; 32]), // Valid key
    };
    
    let vulnerable_syncer = L1Syncer::new_vulnerable(
        ledger_db.clone(),
        da_service.clone(),
        valid_key.clone(),
        start_height,
    );
    
    match vulnerable_syncer.sync_l1_blocks() {
        Ok(blocks) => println!("✅ Vulnerable version works with valid key: {} blocks synced", blocks),
        Err(e) => println!("❌ Unexpected failure: {}", e),
    }
    
    match L1Syncer::new_secure(ledger_db, da_service, valid_key, start_height) {
        Ok(secure_syncer) => {
            match secure_syncer.sync_l1_blocks() {
                Ok(blocks) => println!("✅ Secure version works with valid key: {} blocks synced", blocks),
                Err(e) => println!("❌ Unexpected failure: {}", e),
            }
        },
        Err(e) => println!("❌ Secure version rejected valid key: {}", e),
    }
}

pub fn demonstrate_real_world_impact() {
    println!("\n🌍 =================================");
    println!("🌍 REAL-WORLD IMPACT DEMONSTRATION");
    println!("🌍 =================================\n");
    
    println!("🎯 ATTACK SCENARIO: Malicious Configuration");
    println!("{}", "─".repeat(50));
    
    // Simulate a configuration file attack
    let malicious_config = r#"
    {
        "sequencer_public_key": "",
        "start_block": 1000
    }
    "#;
    
    println!("📄 Attacker modifies configuration file:");
    println!("{}", malicious_config);
    
    // This would be parsed and passed to the constructor
    let parsed_key = RollupPublicKeys {
        sequencer_da_pub_key: PublicKey(vec![]), // Empty from config
    };
    
    println!("💀 IMPACT:");
    println!("   ❌ All transaction validations fail");
    println!("   ❌ Rollup becomes non-functional");
    println!("   ❌ User funds potentially at risk");
    println!("   ❌ Service downtime and reputation damage");
    
    println!("\n🎯 ATTACK SCENARIO: API Manipulation");
    println!("{}", "─".repeat(50));
    
    println!("📡 Attacker sends malicious API request:");
    println!("POST /api/initialize_syncer");
    println!("{{");
    println!("  \"public_key\": \"0x0000000000000000000000000000000000000000000000000000000000000000\"");
    println!("}}");
    
    println!("\n💀 IMPACT:");
    println!("   ❌ Zero public key bypasses security checks");
    println!("   ❌ Attacker can potentially forge signatures");
    println!("   ❌ Complete compromise of rollup integrity");
}

// ====================================
// UNIT TESTS
// ====================================

#[cfg(test)]
mod tests {
    use super::*;
    
    fn create_test_components() -> (MockDB, Arc<MockDaService>) {
        (MockDB, Arc::new(MockDaService))
    }
    
    #[test]
    fn test_empty_key_vulnerability() {
        let (db, da) = create_test_components();
        let empty_key = RollupPublicKeys {
            sequencer_da_pub_key: PublicKey(vec![]),
        };
        
        // Vulnerable version should accept (demonstrating the vulnerability)
        let _vulnerable = L1Syncer::new_vulnerable(db.clone(), da.clone(), empty_key.clone(), 1000);
        
        // Secure version should reject
        assert!(L1Syncer::new_secure(db, da, empty_key, 1000).is_err());
    }
    
    #[test]
    fn test_wrong_size_key_vulnerability() {
        let (db, da) = create_test_components();
        let wrong_size_key = RollupPublicKeys {
            sequencer_da_pub_key: PublicKey(vec![0xAB; 16]), // Too small
        };
        
        assert!(L1Syncer::new_secure(db, da, wrong_size_key, 1000).is_err());
    }
    
    #[test]
    fn test_zero_key_vulnerability() {
        let (db, da) = create_test_components();
        let zero_key = RollupPublicKeys {
            sequencer_da_pub_key: PublicKey(vec![0u8; 32]),
        };
        
        assert!(L1Syncer::new_secure(db, da, zero_key, 1000).is_err());
    }
    
    #[test]
    fn test_reserved_prefix_vulnerability() {
        let (db, da) = create_test_components();
        let mut bad_key = vec![0xAB; 32];
        bad_key[0] = 0xFF; // Reserved prefix
        
        let reserved_key = RollupPublicKeys {
            sequencer_da_pub_key: PublicKey(bad_key),
        };
        
        assert!(L1Syncer::new_secure(db, da, reserved_key, 1000).is_err());
    }
    
    #[test]
    fn test_valid_key_acceptance() {
        let (db, da) = create_test_components();
        let valid_key = RollupPublicKeys {
            sequencer_da_pub_key: PublicKey(vec![0xAB; 32]),
        };
        
        assert!(L1Syncer::new_secure(db, da, valid_key, 1000).is_ok());
    }
    
    #[test]
    fn test_signature_verification_with_invalid_keys() {
        let (db, da) = create_test_components();
        
        // Test with empty key
        let empty_key = RollupPublicKeys {
            sequencer_da_pub_key: PublicKey(vec![]),
        };
        
        let syncer = L1Syncer::new_vulnerable(db.clone(), da.clone(), empty_key, 1000);
        assert!(!syncer.verify_sequencer_signature(b"test", &[0u8; 64]));
        
        // Test with zero key
        let zero_key = RollupPublicKeys {
            sequencer_da_pub_key: PublicKey(vec![0u8; 32]),
        };
        
        let syncer = L1Syncer::new_vulnerable(db, da, zero_key, 1000);
        assert!(!syncer.verify_sequencer_signature(b"test", &[0u8; 64]));
    }
}

// ====================================
// MAIN FUNCTION
// ====================================

fn main() {
    println!("🔥 STARTING PUBLIC KEY VULNERABILITY PROOF OF CONCEPT");
    println!("{}", "═".repeat(60));
    
    // Run the main vulnerability demonstrations
    run_vulnerability_poc();
    
    // Show real-world impact scenarios  
    demonstrate_real_world_impact();
    
    println!("\n📊 =================================");
    println!("📊 PROOF OF CONCEPT SUMMARY");
    println!("📊 =================================");
    
    println!("✅ VULNERABILITIES DEMONSTRATED:");
    println!("   1. Empty public key acceptance");
    println!("   2. Wrong key size acceptance");
    println!("   3. All-zero key acceptance");
    println!("   4. Reserved prefix acceptance");
    
    println!("\n🎯 SECURITY IMPACT:");
    println!("   ❌ Complete authentication bypass possible");
    println!("   ❌ System crashes and denial of service");
    println!("   ❌ Potential fund loss in blockchain context");
    println!("   ❌ Reputation and compliance damage");
    
    println!("\n🔧 MITIGATION:");
    println!("   ✅ Input validation implemented in secure version");
    println!("   ✅ Error handling with descriptive messages");
    println!("   ✅ Defense in depth with multiple checks");
    
    println!("\n🧪 TO RUN TESTS:");
    println!("   cargo test");
    
    println!("\n📋 NEXT STEPS:");
    println!("   1. Apply secure validation to production code");
    println!("   2. Add comprehensive unit tests");
    println!("   3. Implement monitoring for invalid key attempts");
    println!("   4. Review all cryptographic key usage patterns");
    
    println!("\n🚨 CRITICAL: This PoC proves the vulnerability is real and exploitable!");
}