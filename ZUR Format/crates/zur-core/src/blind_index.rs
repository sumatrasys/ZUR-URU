// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! Searchable Symmetric Encryption (SSE): Blind Index Engine
//!
//! Provides deterministic trapdoor Bloom indexing over encrypted `.zur` containers.
//! Allows client applications and untrusted cloud workers to query archive contents
//! (e.g. file names, paths, tags, or metadata tokens) in constant time without disclosing
//! master encryption keys or decrypting any file payloads.

use zur_spec::{BlindIndexEntry, BlindIndexRecord};

pub const BLIND_INDEX_DOM_SEP: &[u8] = b"ZUR-BLIND-INDEX-SEARCH-KEY-V1";

pub struct BlindIndex;

impl BlindIndex {
    /// Derives a dedicated 32-byte search trapdoor key from the archive master key.
    /// This search key can be delegated to search agents without granting payload decryption capability.
    pub fn derive_search_key(master_key: &[u8; 32]) -> [u8; 32] {
        let mut hasher = blake3::Hasher::new_keyed(master_key);
        hasher.update(BLIND_INDEX_DOM_SEP);
        *hasher.finalize().as_bytes()
    }

    /// Tokenizes a relative path and file name into searchable, normalized query keywords.
    pub fn tokenize_path(path: &str) -> Vec<String> {
        let mut tokens = Vec::new();
        let normalized = path.replace('\\', "/");

        // 1. Add full normalized path
        tokens.push(normalized.to_lowercase());

        // 2. Tokenize segments and file name
        for segment in normalized.split('/') {
            if segment.is_empty() {
                continue;
            }
            tokens.push(segment.to_lowercase());

            // Split on common delimiters: '.', '_', '-', ' '
            let sub_tokens: Vec<&str> = segment
                .split(|c: char| c == '.' || c == '_' || c == '-' || c.is_whitespace())
                .filter(|s| !s.is_empty())
                .collect();

            for st in sub_tokens {
                let lower = st.to_lowercase();
                if !tokens.contains(&lower) {
                    tokens.push(lower);
                }
            }
        }

        tokens
    }

    /// Computes the two 256-bit Bloom filter bit indices for a keyword token.
    #[inline]
    pub fn hash_token_indices(
        search_key: &[u8; 32],
        salt: &[u8; 16],
        token: &str,
    ) -> (usize, usize) {
        let mut hasher = blake3::Hasher::new_keyed(search_key);
        hasher.update(salt);
        hasher.update(token.to_lowercase().as_bytes());
        let digest = hasher.finalize();
        let bytes = digest.as_bytes();

        let raw1 = u16::from_le_bytes([bytes[0], bytes[1]]);
        let raw2 = u16::from_le_bytes([bytes[2], bytes[3]]);

        ((raw1 as usize) % 256, (raw2 as usize) % 256)
    }

    /// Generates a 256-bit Bloom filter for a list of tokens.
    pub fn build_bloom_filter(
        tokens: &[String],
        search_key: &[u8; 32],
        salt: &[u8; 16],
    ) -> [u64; 4] {
        let mut filter = [0u64; 4];

        for token in tokens {
            let (idx1, idx2) = Self::hash_token_indices(search_key, salt, token);
            filter[idx1 / 64] |= 1u64 << (idx1 % 64);
            filter[idx2 / 64] |= 1u64 << (idx2 % 64);
        }

        filter
    }

    /// Builds a complete BlindIndexRecord for a list of archive entries (entry_id, full_path).
    pub fn build_record(
        entries: &[(u64, &str)],
        search_key: &[u8; 32],
        salt: [u8; 16],
    ) -> BlindIndexRecord {
        let mut index_entries = Vec::with_capacity(entries.len());

        for (entry_id, path) in entries {
            let tokens = Self::tokenize_path(path);
            let bloom_filter = Self::build_bloom_filter(&tokens, search_key, &salt);
            index_entries.push(BlindIndexEntry {
                entry_id: *entry_id,
                bloom_filter,
            });
        }

        BlindIndexRecord {
            salt,
            entries: index_entries,
        }
    }

    /// Evaluates a search query against a BlindIndexRecord in constant time per entry,
    /// returning the matching entry IDs without decrypting entry metadata.
    pub fn query(record: &BlindIndexRecord, search_key: &[u8; 32], keyword: &str) -> Vec<u64> {
        let (idx1, idx2) = Self::hash_token_indices(search_key, &record.salt, keyword);
        let mask1 = 1u64 << (idx1 % 64);
        let mask2 = 1u64 << (idx2 % 64);
        let word1 = idx1 / 64;
        let word2 = idx2 / 64;

        let mut matches = Vec::new();
        for entry in &record.entries {
            if (entry.bloom_filter[word1] & mask1 != 0) && (entry.bloom_filter[word2] & mask2 != 0)
            {
                matches.push(entry.entry_id);
            }
        }

        matches
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blind_index_search_and_trapdoor_security() {
        let master_key = [0x55u8; 32];
        let search_key = BlindIndex::derive_search_key(&master_key);
        let salt = [0xAAu8; 16];

        let files = vec![
            (1u64, "documents/finance/Q3_Budget_Forecast.xlsx"),
            (2u64, "src/crypto/mlkem.rs"),
            (3u64, "images/company_logo.png"),
            (4u64, "documents/legal/Employment_Contract.pdf"),
        ];

        let record = BlindIndex::build_record(&files, &search_key, salt);
        assert_eq!(record.entries.len(), 4);

        // 1. Query keyword "finance" -> matches entry 1
        let res_finance = BlindIndex::query(&record, &search_key, "finance");
        assert_eq!(res_finance, vec![1]);

        // 2. Query token "budget" -> matches entry 1
        let res_budget = BlindIndex::query(&record, &search_key, "budget");
        assert_eq!(res_budget, vec![1]);

        // 3. Query extension "pdf" -> matches entry 4
        let res_pdf = BlindIndex::query(&record, &search_key, "pdf");
        assert_eq!(res_pdf, vec![4]);

        // 4. Query token "documents" -> matches entry 1 and 4
        let res_docs = BlindIndex::query(&record, &search_key, "documents");
        assert!(res_docs.contains(&1));
        assert!(res_docs.contains(&4));
        assert_eq!(res_docs.len(), 2);

        // 5. Query non-existent keyword -> 0 matches
        let res_missing = BlindIndex::query(&record, &search_key, "bitcoin");
        assert!(res_missing.is_empty());

        // 6. Security Invariance: Querying with incorrect search key returns zero or mismatched results
        let wrong_search_key = [0x99u8; 32];
        let res_wrong = BlindIndex::query(&record, &wrong_search_key, "finance");
        assert_ne!(res_wrong, vec![1]);
    }
}
