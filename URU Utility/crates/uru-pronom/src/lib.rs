// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! URU PRONOM Intelligence & Digital Preservation Engine
//!
//! Sub-microsecond format identification based on the UK National Archives PRONOM
//! technical registry, automated obsolescence auditing, regulatory compliance scanning,
//! anti-cloaking security defense, and forensic file carving.

pub mod carver;
pub mod compliance;
pub mod matcher;
pub mod model;
pub mod preservation;
pub mod signatures;

pub use carver::{CarvedFile, ForensicCarver};
pub use compliance::{ComplianceAlert, ComplianceAuditor, ComplianceReport};
pub use matcher::PronomMatcher;
pub use model::{
    CodecRecommendation, ComplianceTag, FormatCategory, IdentificationConfidence,
    IdentificationResult, PronomFormat, RiskLevel,
};
pub use preservation::{MigrationAdvice, PreservationAuditor, PreservationReport};
pub use signatures::{CompiledSignature, PRONOM_REGISTRY};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identify_pdf_exact() {
        let pdf_sample = b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\ntrailer\n<<>>\nstartxref\n123\n%%EOF\n";
        let res = PronomMatcher::identify_buffers(
            pdf_sample,
            Some(pdf_sample),
            pdf_sample.len() as u64,
            Some("document.pdf"),
        );
        assert_eq!(res.puid, "fmt/18");
        assert_eq!(res.category, FormatCategory::Document);
        assert!(!res.extension_mismatch);
        assert!(!res.is_cloaked);
        assert_eq!(res.confidence, IdentificationConfidence::ExactByteMatch);
    }

    #[test]
    fn test_cloaked_executable_detection() {
        // MZ header disguised as innocent photo
        let mut fake_jpg = vec![0u8; 1024];
        fake_jpg[0] = b'M';
        fake_jpg[1] = b'Z';

        let res = PronomMatcher::identify_buffers(
            &fake_jpg,
            None,
            fake_jpg.len() as u64,
            Some("family_vacation.jpg"),
        );
        assert_eq!(res.puid, "fmt/899");
        assert_eq!(res.category, FormatCategory::Executable);
        assert!(res.extension_mismatch);
        assert!(res.is_cloaked);
        assert_eq!(res.risk_level, RiskLevel::Critical);
    }

    #[test]
    fn test_dicom_hipaa_detection() {
        let mut dcm = vec![0u8; 256];
        dcm[128..132].copy_from_slice(b"DICM");

        let res =
            PronomMatcher::identify_buffers(&dcm, None, dcm.len() as u64, Some("mri_scan.dcm"));
        assert_eq!(res.puid, "fmt/1507");
        assert!(res.compliance_tags.contains(&ComplianceTag::HipaaDicom));
    }

    #[test]
    fn test_precompressed_codec_recommendation() {
        let png_header = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";
        let res = PronomMatcher::identify_buffers(
            png_header,
            None,
            png_header.len() as u64,
            Some("image.png"),
        );
        assert_eq!(res.puid, "fmt/13");
        assert!(res.is_precompressed);
        assert_eq!(res.recommended_codec, CodecRecommendation::Store);
    }

    #[test]
    fn test_forensic_carving() {
        let mut stream = vec![0xCC; 200];
        // Inject PNG header
        stream[50..58].copy_from_slice(b"\x89PNG\r\n\x1a\n");
        // Inject SQLite header
        stream[120..136].copy_from_slice(b"SQLite format 3\x00");

        let carved = ForensicCarver::carve_stream(&stream, 0);
        assert!(carved.iter().any(|c| c.puid == "fmt/13"));
        assert!(carved.iter().any(|c| c.puid == "fmt/729"));
    }

    #[test]
    fn test_ai_tensor_codec_recommendation() {
        // SafeTensors format
        let mut st_header = vec![0u8; 100];
        st_header[0..8].copy_from_slice(&50u64.to_le_bytes());
        st_header[8..10].copy_from_slice(b"{\"");
        let res_st =
            PronomMatcher::identify_buffers(&st_header, None, 1000, Some("model.safetensors"));
        assert_eq!(res_st.puid, "fmt/safetensors");
        assert_eq!(
            res_st.recommended_codec,
            CodecRecommendation::BitshuffleFilter
        );

        // NumPy format
        let mut npy_header = vec![0u8; 100];
        npy_header[0..6].copy_from_slice(b"\x93NUMPY");
        let res_npy = PronomMatcher::identify_buffers(&npy_header, None, 1000, Some("weights.npy"));
        assert_eq!(res_npy.puid, "fmt/npy");
        assert_eq!(
            res_npy.recommended_codec,
            CodecRecommendation::BitshuffleFilter
        );

        // PyTorch checkpoint by extension
        let res_pt = PronomMatcher::identify_buffers(&[], None, 1000, Some("model.pt"));
        assert_eq!(res_pt.puid, "fmt/pytorch");
        assert_eq!(
            res_pt.recommended_codec,
            CodecRecommendation::BitshuffleFilter
        );
    }
}
