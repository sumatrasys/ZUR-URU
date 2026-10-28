# ==============================================================================
# URU Archiving Suite - Fish Completion Script
# ==============================================================================
complete -c uru -f

complete -c uru -n "__fish_use_subcommand" -a "a" -d "Create an archive (.zur, .zip, .tar)"
complete -c uru -n "__fish_use_subcommand" -a "x" -d "Extract files with path traversal protection"
complete -c uru -n "__fish_use_subcommand" -a "l" -d "List entries contained in an archive"
complete -c uru -n "__fish_use_subcommand" -a "t" -d "Test archive integrity and compute multi-hash digests"
complete -c uru -n "__fish_use_subcommand" -a "dlp" -d "Scan for leaked credentials, tokens, or keys"
complete -c uru -n "__fish_use_subcommand" -a "cdr" -d "Content Disarm & Reconstruction: strip macros/scripts"
complete -c uru -n "__fish_use_subcommand" -a "near-dupes" -d "Locality-Sensitive Hashing near-duplicate discovery"
complete -c uru -n "__fish_use_subcommand" -a "diff" -d "Semantic diff and delta analysis between archives"
complete -c uru -n "__fish_use_subcommand" -a "patch" -d "Apply binary delta patch (.urpatch) to reconstruct archive"
complete -c uru -n "__fish_use_subcommand" -a "sweep" -d "Storage triage and Compress & Evict bloat engine"
complete -c uru -n "__fish_use_subcommand" -a "seal" -d "Create detached Reed-Solomon RS16 sidecar container"
complete -c uru -n "__fish_use_subcommand" -a "repair" -d "Audit and repair damaged sectors in-place"
complete -c uru -n "__fish_use_subcommand" -a "mount" -d "Instant zero-extraction virtual filesystem mount (FUSE)"
complete -c uru -n "__fish_use_subcommand" -a "view" -d "Universal In-Terminal QuickLook"
complete -c uru -n "__fish_use_subcommand" -a "identify" -d "PRONOM format identification & anti-cloaking analysis"
complete -c uru -n "__fish_use_subcommand" -a "audit" -d "Digital preservation health and compliance audit"
complete -c uru -n "__fish_use_subcommand" -a "carve" -d "Forensic carving from corrupt archives"
complete -c uru -n "__fish_use_subcommand" -a "bench" -d "Benchmark host throughput and latency"
complete -c uru -n "__fish_use_subcommand" -a "probe" -d "Probe host hardware topology"
complete -c uru -n "__fish_use_subcommand" -a "verify" -d "Verify archive cryptographic signatures"
complete -c uru -n "__fish_use_subcommand" -a "keygen" -d "Generate Ed25519 keypair for archive signing"
complete -c uru -n "__fish_use_subcommand" -a "sfx" -d "Convert archive into standalone self-extracting executable"
complete -c uru -n "__fish_use_subcommand" -a "cockpit" -d "Display real-time telemetry and entropy heatmap"
complete -c uru -n "__fish_use_subcommand" -a "plugin" -d "Hardware accelerator and capability plugin management"
complete -c uru -n "__fish_use_subcommand" -a "donate" -d "Support and sponsor open-source URU development"
complete -c uru -n "__fish_use_subcommand" -a "help" -d "Print help for a subcommand"

complete -c uru -s h -l help -d "Print help information"
complete -c uru -s V -l version -d "Print version information"
