use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Authority types for knowledge validation and weighting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KnowledgeAuthority {
    /// Expert-verified crystalline knowledge with maximum confidence
    CrystallineExpert {
        expert_id: String,
        verification_hash: String,
        confidence: f64, // Always 1.0 for verified experts
        domain: String,
    },
    /// Internet-sourced information with inherent uncertainty
    InternetSource {
        url: String,
        scrape_date: DateTime<Utc>,
        confidence: f64, // Always < 1.0
        reliability_score: f64,
    },
    /// Knowledge derived through reasoning with traceable provenance
    DerivedKnowledge {
        derivation_path: Vec<String>,
        source_authorities: Vec<KnowledgeAuthority>,
        reasoning_confidence: f64,
        discovery_method: String,
    },
}

impl KnowledgeAuthority {
    /// Get the confidence weight for this authority
    pub fn confidence(&self) -> f64 {
        match self {
            KnowledgeAuthority::CrystallineExpert { confidence, .. } => *confidence,
            KnowledgeAuthority::InternetSource { confidence, .. } => *confidence,
            KnowledgeAuthority::DerivedKnowledge {
                reasoning_confidence,
                ..
            } => *reasoning_confidence,
        }
    }

    /// Check if this is crystalline expert knowledge
    pub fn is_crystalline(&self) -> bool {
        matches!(self, KnowledgeAuthority::CrystallineExpert { .. })
    }
}

/// Verification status for knowledge entries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VerificationStatus {
    Verified,
    Pending,
    Disputed,
    Deprecated,
}

/// Knowledge entry with weighted authority and manifold coordinates
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeightedKnowledge {
    pub id: Uuid,
    pub content: String,
    pub authority: KnowledgeAuthority,
    pub verification_status: VerificationStatus,
    pub domain: String,
    pub keywords: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub last_accessed: DateTime<Utc>,
    pub access_count: u64,
}

impl WeightedKnowledge {
    pub fn new_crystalline(
        expert_id: String,
        domain: String,
        content: String,
        keywords: Vec<String>,
    ) -> Self {
        let content_len = content.len();
        Self {
            id: Uuid::new_v4(),
            content: content.clone(),
            authority: KnowledgeAuthority::CrystallineExpert {
                expert_id,
                verification_hash: format!("{content_len:x}"), // Simple hash for now
                confidence: 1.0,
                domain: domain.clone(),
            },
            verification_status: VerificationStatus::Verified,
            domain,
            keywords,
            created_at: Utc::now(),
            last_accessed: Utc::now(),
            access_count: 0,
        }
    }

    pub fn new_derived(
        content: String,
        derivation_path: Vec<String>,
        source_authorities: Vec<KnowledgeAuthority>,
        confidence: f64,
        discovery_method: String,
        domain: String,
        keywords: Vec<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            content,
            authority: KnowledgeAuthority::DerivedKnowledge {
                derivation_path,
                source_authorities,
                reasoning_confidence: confidence,
                discovery_method,
            },
            verification_status: VerificationStatus::Pending,
            domain,
            keywords,
            created_at: Utc::now(),
            last_accessed: Utc::now(),
            access_count: 0,
        }
    }

    /// Mark this knowledge as accessed
    pub fn mark_accessed(&mut self) {
        self.last_accessed = Utc::now();
        self.access_count += 1;
    }
}
