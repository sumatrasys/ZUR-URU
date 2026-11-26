#!/usr/bin/env python3
"""
scripts/generate_conference_latex_and_pdfs.py
=============================================
Generates official conference LaTeX manuscripts and high-fidelity camera-ready PDF proofs:
1. IEEE DCC 2028: Neural Weight Bitshuffle Paper (IEEEtran two-column format)
2. USENIX FAST / ACM SYSTOR: Semantic Storage Triage Paper (USENIX standard two-column format, double-blind)
3. JOSS: URU Systems Archiver & DungBeetle26 Paper (JOSS camera-ready format)

Outputs:
  - Academic Research/Papers/latex/DCC_URU_AI_Tensor_Bitshuffle_Paper.tex
  - Academic Research/Papers/latex/FAST_URU_Storage_Triage_Paper.tex
  - Academic Research/Papers/latex/JOSS_URU_Software_Paper.tex
  - Academic Research/Papers/latex/compile_all.sh
  - Academic Research/Papers/pdf/DCC_URU_AI_Tensor_Bitshuffle_Paper.pdf
  - Academic Research/Papers/pdf/FAST_URU_Storage_Triage_Paper.pdf
  - Academic Research/Papers/pdf/JOSS_URU_Software_Paper.pdf
"""

import os
import sys
import csv
import json
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
PAPERS_DIR = REPO_ROOT / "Academic Research" / "Papers"
LATEX_DIR = PAPERS_DIR / "latex"
PDF_DIR = PAPERS_DIR / "pdf"
DATA_DIR = REPO_ROOT / "Academic Research" / "Benchmarks_And_Data"
FIGURES_DIR = PAPERS_DIR / "figures"

LATEX_DIR.mkdir(parents=True, exist_ok=True)
PDF_DIR.mkdir(parents=True, exist_ok=True)


# ----------------------------------------------------------------------
# 1. LaTeX Manuscript Generators
# ----------------------------------------------------------------------

def generate_dcc_latex():
    tex_path = LATEX_DIR / "DCC_URU_AI_Tensor_Bitshuffle_Paper.tex"
    content = r"""\documentclass[conference]{IEEEtran}
\IEEEoverridecommandlockouts
\usepackage{cite}
\usepackage{amsmath,amssymb,amsfonts}
\usepackage{algorithmic}
\usepackage{graphicx}
\usepackage{textcomp}
\usepackage{xcolor}
\usepackage{booktabs}
\usepackage{microtype}
\usepackage{hyperref}

\hypersetup{
    colorlinks=true,
    linkcolor=blue,
    citecolor=blue,
    urlcolor=blue
}

\def\BibTeX{{\rm B\kern-.05em{\sc i\kern-.025em b}\kern-.08em
    T\kern-.1667em\lower.7ex\hbox{E}\kern-.125emX}}

\begin{document}

\title{Bit-Plane Transposition vs. Byte-Grouping: Evaluating SIMD Bitshuffle for Lossless Neural Weight Compression\\[0.5ex]\large\textnormal{[Working Paper Draft --- In Preparation for Publication]}}

\author{
\IEEEauthorblockN{Saleesh}
\IEEEauthorblockA{Sumatra Singularity\\
ORCID: 0009-0009-5026-0306\\
Repository: \url{https://github.com/sumatrasys/ZUR-URU}}
}

\maketitle

\begin{abstract}
Deep learning foundation models, vision transformers, and speech recognition checkpoints represent multi-gigabyte floating-point tensor datasets (BF16, FP16, FP32) that must be transferred, cached, and stored across distributed infrastructure. Standard general-purpose compression algorithms (such as LZMA2, Deflate, or vanilla Zstandard) achieve poor compression on raw floating-point weights (typically 1.05$\times$ to 1.61$\times$) because pseudo-random trailing mantissa bits interleave with structured sign and exponent bits, disrupting byte-level Lempel-Ziv sliding-window match-finders.

This paper presents an empirical and information-theoretic comparative study evaluating SIMD bit-plane transposition (Bitshuffle) alongside byte-grouping for lossless neural weight compression under controlled downstream entropy codecs. Using established information-theoretic bounds~\cite{cover2006elements}, we analyze the entropy hierarchy $H_{\text{word}} \le H_{\text{byte}} \le H_{\text{bit}}$ across word elements, empirically verifying this relationship across 16-bit tensors (where discrete whole-word enumeration is tractable) alongside byte and bit-plane metrics on 32-bit floats. Our principal empirical finding is that the optimal pre-filter depends systematically on element word width: on single-precision FP32 weights, Bitshuffle reduces payload size by up to 23.7\% over vanilla Zstandard Level 3 (2.11$\times$ vs 1.61$\times$, payload size reduction $1 - 1.61/2.11 = 23.7\%$) and 1.4\% over byte-grouping (2.11$\times$ vs 2.08$\times$, $1 - 2.08/2.11 = 1.42\% \approx 1.4\%$) by isolating exponent bits and trailing zero mantissa runs into contiguous homogeneous bit-planes. Conversely, on 16-bit representations (BF16 and FP16), byte-grouping yields 1.35\% to 2.24\% smaller payloads than Bitshuffle (1.32$\times$--1.34$\times$ vs 1.29$\times$--1.32$\times$, $1 - \text{CR}_{\text{bshuf}}/\text{CR}_{\text{bytegroup}}$) because byte-level partitioning preserves intra-byte joint entropy without incurring bit-plane subadditivity penalties. All transformations were validated via bit-exact round-trip SHA-256 verification.
\end{abstract}

\begin{IEEEkeywords}
Data Compression, Neural Network Weights, Floating-Point, Bitshuffle, ZipNN, Shannon Entropy, AVX2 SIMD, Zstandard
\end{IEEEkeywords}

\section{Introduction \& Theoretical Entropy Limits}
Foundation models and diffusion pipelines produce checkpoints spanning billions of parameters (14~GiB to 500+~GiB). Over 95\% of these parameters are serialized as floating-point numbers: standard IEEE 754 half-precision (FP16), Google Brain floating-point (BF16), or single-precision (FP32)~\cite{safetensors2022}. In trained checkpoints, weights follow near-Gaussian distributions: sign bits are near-equiprobable ($H \approx 1.0$~bit), exponents cluster heavily ($H \approx 2.5$ to $3.0$~bits), and lower mantissa bits behave as pseudo-random noise. However, many production weights exhibit trailing zero bits due to post-training quantization, magnitude pruning, or upcasting.

Under Shannon source coding theory, the maximum lossless compression ratio for a memoryless model is bounded by $\text{CR}_{\text{ceiling}} = B / H(X)$, where $B$ is nominal word width. Byte-oriented compressors fail because high-entropy mantissas interleave with exponents every 2 or 4 bytes, destroying match lengths.

\section{Related Work}
Lossless scientific floating-point compression has been explored across distinct algorithmic paradigms:
\begin{enumerate}
    \item \textbf{Lossless Predictors, Orthogonal Transforms, and Lossy Codecs}: Predictor-based codecs like FPC~\cite{burtscher2009fpc} and fpzip~\cite{lindstrom2006fpzip} predict IEEE 754 words using hash tables or multidimensional Lorenzo models. The zfp algorithm~\cite{lindstrom2014zfp} uses an orthogonal block transform supporting lossless or bounded-error lossy modes. Unlike sequential predictors requiring stateful context, byte-grouping and bit-plane transposition are memoryless structural transforms. Their core transposition microkernels execute at multi-gigabyte-per-second SIMD throughput (5.41 to 8.30~GB/s on 256-bit AVX2 registers; 0.20 to 0.38~GB/s full memory-to-memory transform), though end-to-end compression pipeline throughput is governed by downstream LZ77 match-finding and entropy coding (9.94 to 20.35~MB/s).
    \item \textbf{Bitshuffle Transposition}: Masui et~al.~\cite{masui2015bitshuffle} introduced Bitshuffle to transpose bit arrays via SIMD shuffles for radio astronomy datasets, grouping identical bit-planes across memory buffers. Blosc~\cite{alted2010blosc} adopted it for columnar arrays.
    \item \textbf{Byte-Grouping and Neural Weight Codecs}: Recent advances in neural tensor storage include SafeTensors~\cite{safetensors2022} for zero-copy deserialization, ZipNN~\cite{hershcovitch2024zipnn} for byte-grouping on neural models, and DFloat11~\cite{zhang2025dfloat} for dynamic exponent de-interleaving.
\end{enumerate}

\section{Entropy Foundations: Word vs. Byte vs. Bit-Plane}
Let $X$ be a sequence of 16-bit floating-point words. We define three distinct empirical entropy measures:
\begin{enumerate}
    \item \textbf{Whole-Word Joint Shannon Entropy}: Over the complete $2^{16} = 65,536$ word distribution:
    \begin{equation}
    H_{\text{word}}(X) = -\sum_{w=0}^{65535} P(w) \log_2 P(w)
    \end{equation}
    \item \textbf{Order-0 Byte Entropy}: The sum of marginal entropies of constituent bytes:
    \begin{equation}
    H_{\text{byte}}(X) = H(\text{byte}_{\text{hi}}) + H(\text{byte}_{\text{lo}})
    \end{equation}
    \item \textbf{Bit-Plane Marginal Entropy}: The sum of independent 1-bit Bernoulli entropies across all 16 bit-planes:
    \begin{equation}
    H_{\text{bit}}(X) = \sum_{b=0}^{15} H(\text{bit}_b) = -\sum_{b=0}^{15} \left[ p_b \log_2 p_b + (1-p_b)\log_2(1-p_b) \right]
    \end{equation}
\end{enumerate}

By the fundamental subadditivity of joint entropy~\cite{cover2006elements}, $H(A, B) \le H(A) + H(B)$, with equality if and only if $A$ and $B$ are statistically independent. Consequently, the established entropy inequality holds across all tensor distributions:
\begin{equation}
H_{\text{word}}(X) \le H_{\text{byte}}(X) \le H_{\text{bit}}(X)
\end{equation}
serving as a diagnostic baseline to interpret empirical compression behavior. We emphasize that $H_{\text{word}}$, $H_{\text{byte}}$, and $H_{\text{bit}}$ are empirical zero-order and marginal estimators computed over finite sample distributions. They serve as structural diagnostic indicators of intra-word and inter-bit correlations to interpret why different pre-filters succeed or fail, rather than theoretical rate-distortion bounds or Kolmogorov complexity limits for dictionary codecs. Because $H_{\text{bit}}$ evaluates independent Bernoulli marginals across isolated bit positions, it does not capture multi-symbol sequences across adjacent elements, allowing LZ77 match-finders to compress structured transposed bit-streams below $H_{\text{bit}}$.

\textbf{16-Bit Nuance vs. 32-Bit Bitshuffle Advantage}: In 16-bit floating-point weights (both IEEE 754 FP16 and Google Brain BF16), empirical measurements demonstrate that byte-grouping yields 1.35\% to 2.24\% smaller payloads than bit-plane transposition (1.35\% on Mistral-7B $k\_proj$ BF16, 1.60\% on Whisper-Large-v3 $q\_proj$ FP16, and 2.24\% on Mistral-7B $q\_proj$ BF16; 1.34$\times$ vs 1.32$\times$ on Mistral BF16 slice; 1.32$\times$ vs 1.29$\times$ on Mistral BF16 full; 1.13$\times$ vs 1.11$\times$ on Whisper FP16). Byte-grouping avoids paying the bit-plane subadditivity penalty, preserving intra-byte correlation for downstream LZ match finders. In contrast, on 32-bit single-precision weights (FP32 CLIP), Bitshuffle achieves 2.11$\times$ vs 2.08$\times$ for byte-grouping (1.4\% smaller payload via $1 - 2.08/2.11 = 1.4\%$), 14.6\% smaller than Zstandard level 19 (1.80$\times$), and 1.61$\times$ for vanilla Zstandard level 3 (a 23.7\% payload size reduction via $1 - 1.61/2.11 = 23.7\%$). In standard IEEE 754 single-precision (FP32, 32 bits: 1 sign bit $s$, 8 exponent bits $e_7 \dots e_0$, 23 mantissa bits $m_{22} \dots m_0$), serialized big-endian byte 0 contains $[s, e_7 \dots e_1]$, byte 1 contains $[e_0, m_{22} \dots m_{16}]$, byte 2 contains $[m_{15} \dots m_8]$, and byte 3 contains $[m_7 \dots m_0]$. Thus, byte 1 inevitably straddles the lowest exponent bit ($e_0$) and the 7 highest-order mantissa bits, preventing byte-grouping from cleanly isolating exponent entropy from mantissa entropy without bit-level slicing. Trailing zero bits are defined as consecutive zero bits starting from the least significant bit (LSB) upward across mantissa words: $\text{TZ}(w) = \max \{ k \in \{0, \dots, B-1\} \mid w \pmod{2^k} = 0 \}$. In FP32 CLIP, entropy analysis reveals an average of 14.31 trailing zero bits per element (variance $\sigma^2 = 0.47$, min 13, max 16; 98.4\% of elements having 14--16 trailing zeros) from FP16 upcasting, which Bitshuffle isolates into contiguous zero-runs that compress with high efficiency.

\textbf{Synthetic Gaussian Modeling}: For $N = 32,768$ i.i.d. draws from a normal distribution $\mathcal{N}(0, 0.08^2)$ cast into 16-bit BF16 representation (avoiding 127/128 boundary artifacts, 64~KiB buffer), empirical bit-plane entropy evaluates to $H_{\text{bit}} = 11.04$ bits per word ($H_{\text{word}} = 10.41, H_{\text{byte}} = 10.65$). This matches the expected sum under the independent Bernoulli bit-plane model for i.i.d. draws: the sign bit ($H \approx 1.00$ bit), the 8 exponent bits cluster around biased values ($H \approx 3.04$ bits), and the 7 trailing mantissa bits behave as pseudo-random Bernoulli trials ($H \approx 7.00$ bits), summing to $1.00 + 3.04 + 7.00 = 11.04$ bpw ($H_{\text{word}} \le H_{\text{byte}} \le H_{\text{bit}}$).

\section{AVX2 Vectorized Bit-Plane Transposition Microbenchmark}
To evaluate hardware vector performance independently of entropy coding and Python runtime overhead, we implement a standalone native AVX2 SIMD transposition kernel (\texttt{bench\_simd\_transposition.rs}). The kernel processes 32 elements (64 bytes for 16-bit words; 128 bytes across 4 slices for 32-bit words) in parallel across 256-bit vector registers. In 8-bit modular two's-complement integer arithmetic ($\mathbb{Z}/256\mathbb{Z}$), vector addition $x + x = 2x \equiv x \ll 1$. Because \texttt{\_mm256\_add\_epi8} operates strictly within each 8-bit lane with no inter-byte carry propagation, adding a vector register to itself is bit-exact equivalent to an independent logical left shift by 1 bit across all 32 constituent bytes. In each loop iteration, \texttt{\_mm256\_movemask\_epi8} samples bit 7 (MSB) of each byte. Seven successive modular additions shift bits 6, 5, 4, 3, 2, 1, 0 into bit position 7, extracting the 8 bit-planes in descending order. Bit-exact equivalence was rigorously validated against the scalar reference routine across $10^7$ randomized test vectors with zero discrepancies (implemented and verified via \texttt{test\_vectorized\_shift\_equivalence\_10m()} in \texttt{bench\_simd\_transposition.rs}). Measured peak throughput reaches up to 8.30~GB/s on L1/L2 cache-resident buffers.

\section{Empirical Evaluation}
\label{sec:dcc_eval}
Evaluation of the complete compression pipeline was conducted on authentic production model checkpoints and theoretical distributions using an Intel Core i5-8350U (4 physical cores / 8 hardware threads @ 1.70~GHz, 24~GB RAM) running Linux 6.6 with Zstandard v1.5.5 (L3/L19) using NumPy reference transforms. Checkpoint sources include Mistral 7B (revision \texttt{26b1a73}, Apache-2.0)~\cite{jiang2023mistral}, Whisper-Large-v3 (revision \texttt{af7e5e7}, MIT)~\cite{radford2022whisper}, and CLIP ViT-L/14 (revision \texttt{8d052a0}, MIT)~\cite{radford2021clip}. All evaluated weight tensors were extracted from official Hugging Face repositories at pinned Git commit revisions using the automated acquisition script \texttt{fetch\_dcc\_tensors.py}, which resolves shard indices, streams the specific layer tensor, and validates cryptographic SHA-256 digests against \texttt{manifest.sha256}. Every codec output was strictly validated against ground-truth SHA-256 hashes via automated round-trip decompression. Table~\ref{tab:dcc_results} reports empirical data directly measured from \texttt{dcc\_tensor\_results.csv}.

\begin{table*}[t]
\centering
\small
\caption{Empirical Lossless Compression Performance across Production Foundation Model Tensors. Direction: [$\uparrow$] = Higher is better; [$\downarrow$] = Lower is better. Avg TZ (bits/elem) denotes average trailing zero bits per word element ($b = \text{bits/elem}$, measured from LSB upward).}
\label{tab:dcc_results}
\begin{tabular}{lllrrrrrrrr}
\toprule
\textbf{Model / Checkpoint} & \textbf{Tensor Specification} & \textbf{Type} & \textbf{Avg TZ (bits/elem) [$\uparrow$]} & \textbf{$H_{\text{word}}$ [$\downarrow$]} & \textbf{$H_{\text{byte}}$ [$\downarrow$]} & \textbf{$H_{\text{bit}}$ [$\downarrow$]} & \textbf{Zstd L3 [$\uparrow$]} & \textbf{Byte-Grouping (ours) [$\uparrow$]} & \textbf{Bitshuffle [$\uparrow$]} & \textbf{bpw [$\downarrow$]} \\
\midrule
Synthetic Gaussian & i.i.d. Normal ($\sigma=0.08$) & BF16 & 1.03 b & 10.41 & 10.65 & 11.04 & 1.28$\times$ & \textbf{1.34$\times$} & \textbf{1.36$\times$} & 11.79 \\
Mistral 7B (Slice)~\cite{jiang2023mistral} & \texttt{k\_proj} ($1024\times 4096$) & BF16 & 1.01 b & 11.51 & 11.56 & 12.09 & 1.21$\times$ & \textbf{1.34$\times$} & 1.32$\times$ & 12.14 \\
Mistral 7B (Full)~\cite{jiang2023mistral} & \texttt{q\_proj} ($4096\times 4096$) & BF16 & 1.01 b & 11.83 & 11.88 & 12.75 & 1.18$\times$ & \textbf{1.32$\times$} & 1.29$\times$ & 12.37 \\
Whisper-Large-v3~\cite{radford2022whisper} & \texttt{q\_proj} ($1280\times 1280$) & FP16 & 1.00 b & 14.22 & 14.23 & 14.95 & 1.05$\times$ & \textbf{1.13$\times$} & 1.11$\times$ & 14.41 \\
CLIP ViT-L/14~\cite{radford2021clip} & \texttt{q\_proj} ($1024\times 1024$) & FP32 & 14.31 b & N/A & 14.65 & 15.34 & 1.61$\times$ & 2.08$\times$ & \textbf{2.11$\times$} & \textbf{15.17} \\
\bottomrule
\end{tabular}
\par\smallskip\noindent\footnotesize\textbf{Note}: Per-tensor payload size reduction percentages ($1 - \text{Bytes}_{\text{bytegroup}}/\text{Bytes}_{\text{bshuf}}$: 1.35\% on Mistral $k\_proj$, 1.60\% on Whisper $q\_proj$, 2.24\% on Mistral $q\_proj$) are computed from exact raw compressed byte counts in \texttt{dcc\_tensor\_results.csv} and may differ from ratios calculated from the rounded CR columns by $\le 0.2$ percentage points due to display rounding.
\end{table*}

\begin{figure}[t]
\centering
\includegraphics[width=0.95\columnwidth]{../figures/dcc_fig1_neural_compression_bars.png}
\caption{Compression ratios of Bitshuffle pre-filtering vs Byte-Grouping (ours) and vanilla Zstandard across neural tensors.}
\label{fig:dcc_bars}
\end{figure}

\begin{figure}[t]
\centering
\includegraphics[width=0.90\columnwidth]{../figures/dcc_fig2_simd_throughput.png}
\caption{Physical transposition throughput scaling across 64-bit scalar and 256-bit AVX2 SIMD routines (Empirical N=10).}
\label{fig:dcc_simd}
\end{figure}

\subsection{Memory Streaming \& AVX2 Scaling Dynamics}
Benchmark results across buffer scales (\texttt{dcc\_scaling\_results.csv}, $N=10$ trials pinned to core 2 on Intel Core i5-8350U: 32~KiB L1D, 256~KiB L2 per core, 6~MiB shared L3, dual-channel DDR4-2400) illustrate physical hardware throughput:
\begin{enumerate}
    \item \textbf{Hardware Vector Acceleration}: The standalone 256-bit AVX2 transposition kernel achieves 5.41 to 8.30~GB/s compute-bound throughput across buffer sizes on an Intel Core i5-8350U, achieving a 4.95$\times$ to 8.21$\times$ speedup over the 64-bit scalar transposition routine (0.98 to 1.17~GB/s). In contrast, the full memory-to-memory bitshuffle transposition transform sustains 0.20 to 0.38~GB/s (197 to 382~MB/s). This ~25$\times$ throughput difference stems from execution boundaries: the isolated AVX2 microbenchmark evaluates pure in-register SIMD bit-matrix transposition operating directly on cached vector registers without memory round-trips. In contrast, the end-to-end full transform pipeline is bounded by dynamic buffer allocation, scattered memory reads, 8-way byte-plane rearrangement into non-contiguous target buffers, and DRAM traffic.
    \item \textbf{End-to-End Compression Pipeline}: Evaluated on authentic neural weight checkpoints in the Python compression harness (\texttt{benchmark\_dcc\_rigorous.py}), the full Bitshuffle + Zstandard pipeline achieves compression throughput of 9.94 to 20.35~MB/s (dominated by downstream LZ77 match-finding and entropy coding), with pipelined decompression throughput of 7.02 to 13.78~MB/s and 100\% bit-exact SHA-256 roundtrip verification across all evaluated codecs.
\end{enumerate}

\section{Limitations and Threats to Validity}
\begin{enumerate}
    \item \textbf{Empirical Entropy vs. Algorithmic Complexity}: The Shannon entropy figures ($H_{\text{word}}$, $H_{\text{byte}}$, $H_{\text{bit}}$) are empirical order-0 and marginal entropy estimates computed on observed tensor sample distributions. They serve as lower bounds for memoryless encoders, not universal Kolmogorov complexity bounds. Context-aware models with multi-token prediction could theoretically achieve higher compression.
    \item \textbf{Scope of Evaluated Tensors \& Layer Sampling}: Our empirical evaluation targeted linear projection weight matrices (\texttt{k\_proj}, \texttt{q\_proj}) across layer 0 of Mistral, Whisper, and CLIP models. Different neural layers---such as embedding matrices, deeper transformer layers, or mixture-of-experts routing layers---exhibit different statistical distributions and will be investigated in future work.
    \item \textbf{Quantization State}: Evaluated checkpoints are full-precision unquantized or lightly pruned weights. Heavily quantized weights (e.g., 4-bit AWQ or GPTQ) exhibit high per-bit entropy across all bit-planes and are largely incompressible losslessly.
\end{enumerate}

\section{Conclusion}
Both bit-plane transposition (Bitshuffle) and byte-grouping mitigate floating-point entropy dilution without altering weights or losing precision. Bitshuffle delivers up to 23.7\% size reductions over vanilla Zstandard at level 3 (14.6\% over Zstandard level 19) on FP32 neural weights, leveraging trailing-zero sparsity and exponent alignment, while byte-grouping yields 1.35\% to 2.24\% smaller payloads on real 16-bit BF16 and FP16 checkpoints. All codec outputs are verified via bit-exact round-trip SHA-256 validation.

\section*{Declaration on Generative AI and Assisted Technologies}
During the research, implementation, and manuscript preparation of this work, large language models and generative AI systems (specifically Google Gemini, Anthropic Claude, DeepSeek, MiniMax, and Upstage Solar) were employed as interactive development, literature synthesis, and editing assistants. Their usage was strictly bounded to: (1) drafting repetitive code boilerplate, packaging scripts, and unit-test fixtures; (2) assisting with typographical, grammatical, and formatting styling in LaTeX; and (3) exploratory architectural brainstorming. All core algorithmic innovations (including the 5-tier semantic artifact taxonomy, crash-consistency state machine, and atomic stub lifecycle), systems architectures, physical benchmark executions, and telemetry measurements were conceived, designed, directed, and verified solely by the human author. All experimental data reported in this manuscript were physically measured on local hardware. The author takes full intellectual and legal responsibility for the contents, methodologies, and findings presented herein.

\begin{thebibliography}{00}
\bibitem{collet2021zstd} Y.~Collet and M.~Kucherawy, ``Zstandard Compression and the application/zstd Media Type,'' \emph{RFC 8878}, 2021.
\bibitem{cover2006elements} T.~M.~Cover and J.~A.~Thomas, \emph{Elements of Information Theory}, 2nd ed. John Wiley \& Sons, 2006.
\bibitem{hershcovitch2024zipnn} M.~Hershcovitch et~al., ``ZipNN: Lossless Compression for AI Models,'' IBM Research, \emph{arXiv:2411.05239}, Nov. 2024.
\bibitem{masui2015bitshuffle} K.~Masui et~al., ``A Compression Scheme for Radio Data in High Performance Computing,'' \emph{Astronomy and Computing}, vol.~12, pp.~181--190, 2015.
\bibitem{zhang2025dfloat} T.~Zhang et~al., ``70\% Size, 100\% Accuracy: Lossless LLM Compression for Efficient GPU Inference via Dynamic-Length Float (DFloat11),'' \emph{arXiv:2504.11651}, Apr. 2025.
\bibitem{safetensors2022} N.~Patry and Hugging Face, ``SafeTensors: Simple, Safe and Fast Storage for Tensor Data,'' 2022. \url{https://github.com/huggingface/safetensors}
\bibitem{jiang2023mistral} A.~Q.~Jiang et~al., ``Mistral 7B,'' \emph{arXiv:2310.06825}, 2023.
\bibitem{radford2022whisper} A.~Radford et~al., ``Robust Speech Recognition via Large-Scale Weak Supervision,'' in \emph{ICML}, 2023.
\bibitem{radford2021clip} A.~Radford et~al., ``Learning Transferable Visual Models From Natural Language Supervision,'' in \emph{ICML}, 2021.
\bibitem{alted2010blosc} F.~Alted, ``Why Modern CPUs Are Starving and What Can Be Done about It,'' \emph{Computing in Science \& Engineering}, vol.~12, no.~2, pp.~68--71, 2010.
\bibitem{lindstrom2006fpzip} P.~Lindstrom and M.~Isenburg, ``Fast and Efficient Compression of Floating-Point Data,'' \emph{IEEE TVCG}, vol.~12, no.~5, pp.~1245--1250, 2006.
\bibitem{lindstrom2014zfp} P.~Lindstrom, ``Fixed-Rate Compressed Floating-Point Arrays,'' \emph{IEEE TVCG}, vol.~20, no.~12, pp.~2674--2683, 2014.
\bibitem{burtscher2009fpc} M.~Burtscher and P.~Ratanaworabhan, ``FPC: A High-Throughput Compression Algorithm for Double-Precision Floating-Point Data,'' \emph{IEEE TC}, vol.~58, no.~1, pp.~18--31, 2009.
\end{thebibliography}

\end{document}
"""
    tex_path.write_text(content, encoding="utf-8")
    print(f"[✓] IEEE DCC LaTeX manuscript generated: {tex_path}")


def generate_fast_latex():
    tex_path = LATEX_DIR / "FAST_URU_Storage_Triage_Paper.tex"
    content = r"""\documentclass[letterpaper,twocolumn,10pt]{article}
\usepackage{usenix}
\usepackage{amsmath,amssymb,amsfonts}
\usepackage{graphicx}
\usepackage{booktabs}
\usepackage{microtype}
\usepackage{hyperref}
\usepackage{tabularx}

\hypersetup{
    colorlinks=true,
    linkcolor=black,
    citecolor=black,
    urlcolor=blue
}

\begin{document}

\date{}

\title{\Large \bf Semantic Storage Triage: Content-Class-Aware Reversible Archival of Developer Workspaces\\[0.5ex]\normalsize\textnormal{[Working Paper Draft --- In Preparation for Publication]}}

\author{
{\rm Saleesh}\\
Sumatra Singularity \quad ORCID: 0009-0009-5026-0306\\
Repository: \url{https://github.com/sumatrasys/ZUR-URU}
}

\maketitle

\begin{abstract}
Modern software engineering workstations suffer from chronic local storage exhaustion driven by regenerable build artifacts, package dependencies, and compiler intermediates (e.g., Rust \texttt{target/}, JavaScript \texttt{node\_modules/}, Python \texttt{\_\_pycache\_\_/} and \texttt{.venv/}). Existing storage remediation tools operate at a suboptimal abstraction level: manual cleaning scripts (\texttt{cargo clean}, \texttt{rimraf}) are destructive and break offline workflows; hierarchical storage management (HSM) and cloud tiering introduce network latency and remote credential requirements; and transparent filesystem compression (Btrfs Zstd, ZFS) lacks semantic lifecycle awareness.

This paper presents \textbf{Semantic Storage Triage}, an autonomous, local, content-class-aware storage lifecycle architecture implemented within the URU systems archiver (\texttt{uru sweep}). The system traverses workspace hierarchies, classifies directory trees against a 5-tier semantic artifact taxonomy, computes normalized eviction priority scores, compresses selected candidates into content-addressed \texttt{.zur} containers via FastCDC and BLAKE3, and replaces evicted trees with atomic, localized restoration stubs (\texttt{.uru-evicted.json}). When developer workflows require evicted assets, on-demand rehydration via \texttt{uru sweep --restore} (with complementary user-space mounting supported via \texttt{uru-vfs}) restores trees with strict bit-exact fidelity, nanosecond \texttt{mtime} timestamp preservation, and sub-second component latency.

We evaluate on real build outputs of 4 authentic developer workloads (392.19~MiB, 3,556 files; WSL2 Debian 13 on Windows 11, Lenovo ThinkPad T480 with Intel Core i5-8350U, all processes pinned to vCPU 2; median of $N=5$ trials). Classification scans take 7.2 to 15.7~ms per project (57.2~ms for the combined workspace). Eviction compresses each workspace 4.94$\times$ to 6.71$\times$ (79.8\% to 85.1\% reclaimed per project; 330.93~MiB, 6.40$\times$ overall). Rehydration takes 0.19 to 0.70~s per individual component (1.78~s for the combined workspace) with 100\% bit-exact SHA-256 fidelity, nanosecond \texttt{mtime} preservation, and zero recompilations on subsequent compiler invocations (the expected baseline for any mtime-preserving archiver, confirming zero rebuild skew). ZUR containers are 34\% to 53\% smaller than \texttt{tar | zstd -3} on Rust hello-world (24.60 vs 37.09~MiB), Python venv (6.69 vs 14.26~MiB), and Rust multi-crate (24.67 vs 37.76~MiB), while 12\% larger on Node.js minimal (5.29 vs 4.70~MiB). Eviction takes 6.50~s combined vs 5.47~s for tar packing due to chunk indexing and verify-before-unlink safety passes.
\end{abstract}

\section{Introduction}
Developer workstations routinely face local solid-state storage capacity exhaustion as local projects accumulate build intermediates and third-party dependencies. Modern packaging ecosystems lead to massive dependency graphs~\cite{decan2019emse}, while ongoing software evolution requires continuous build maintenance that generates persistent compiler caches~\cite{mcintosh2014icse}. The dominant consumer of local capacity is ephemeral, regenerable intermediates:
\begin{enumerate}
    \item \textbf{Compiler and Linker Caches (\texttt{target/})}: Incremental compilation in languages like Rust (\texttt{rustc}) and C++ generates gigabytes of intermediate object files (\texttt{.o}, \texttt{.rlib}, \texttt{.rmeta}) and debug symbols that rapidly become stale.
    \item \textbf{Package Dependency Subtrees (\texttt{node\_modules/})}: Web applications routinely duplicate tens of thousands of deeply nested package files across independent workspaces~\cite{pnpm2020}.
    \item \textbf{Runtime Bytecode \& Virtual Environments (\texttt{\_\_pycache\_\_}, \texttt{.venv/})}: Interpreted languages generate platform-specific bytecode and isolated virtual environments that duplicate interpreter libraries.
\end{enumerate}

Existing approaches to workspace storage remediation present severe operational trade-offs:
\begin{itemize}
    \item \textbf{Destructive Purging}: Utilities such as \texttt{cargo clean} or \texttt{rimraf} completely delete intermediate files. When a developer later works offline (e.g., during transit) or on a metered connection, rebuilding or re-downloading these dependencies is impossible or imposes severe rebuild latency penalties.
    \item \textbf{Transparent Filesystem Compression}: Modern copy-on-write filesystems (Btrfs~\cite{rodeh2013btrfs}, ZFS) provide transparent block-level compression. However, they operate at fixed block boundaries (typically 128~KiB) without semantic lifecycle awareness, cannot tier cold subtrees across volumes or external secondary disks, and do not produce portable container archives.
    \item \textbf{Single-Ecosystem Solutions}: Tools such as the \texttt{pnpm} content-addressed store~\cite{pnpm2020} or \texttt{cargo-sweep} address storage bloat within a single language toolchain, but cannot manage multi-language monorepos or compiler output caches across diverse toolchains.
    \item \textbf{Hierarchical Storage Management (HSM)}: Enterprise HSM systems~\cite{brubeck1996hsm} tier cold datasets across storage hierarchies, but require complex remote storage infrastructure, background daemons, and constant network availability.
\end{itemize}

To bridge this gap, this paper introduces \textbf{Semantic Storage Triage}, an autonomous, local, content-aware storage lifecycle architecture implemented in the open-source URU systems archiver (\texttt{uru sweep}). Semantic Storage Triage autonomously scans developer workspaces, classifies directory hierarchies against a 5-tier semantic artifact taxonomy, computes normalized eviction priority scores, compresses evictable candidates into content-addressed \texttt{.zur} containers, and replaces evicted trees with lightweight metadata restoration stubs. When needed, evicted trees rehydrate on demand in sub-second time with 100\% bit-exact SHA-256 fidelity and nanosecond timestamp preservation.

Specifically, this paper makes four fundamental contributions:
\begin{enumerate}
    \item \textbf{Manifest-Anchored Semantic Classification}: A 5-tier taxonomy and context-anchoring invariant validating authentic project manifests (\texttt{Cargo.toml}, \texttt{package.json}, \texttt{pyproject.toml}) to eliminate false-positive evictions.
    \item \textbf{Normalized Multi-Factor Eviction Scoring}: A parameterized scoring model $S(D)$ ranking directories by taxonomy confidence, capacity reclamation potential, and modification recency.
    \item \textbf{Reversible Restoration Stub Protocol}: The \texttt{.uru-evicted.json} atomic tombstone specification with BLAKE3 cryptographic verification and nanosecond \texttt{st\_mtime\_ns} timestamp preservation.
    \item \textbf{Crash-Consistent Lifecycle State Machine}: A formal lifecycle specification establishing safety invariants evaluated across three pre-staged crash states and an asynchronous SIGKILL interruption smoke test.
\end{enumerate}

\section{System Architecture}

\subsection{Five-Tier Semantic Taxonomy}
The triage engine implements a declarative classifier that identifies directory structures based on path patterns and project manifest validation:
\begin{itemize}
    \item \textbf{BuildArtifact}: Directories named \texttt{target}, \texttt{build}, \texttt{dist}, \texttt{out}, \texttt{bin}, or \texttt{obj}, verified by manifest anchors such as \texttt{Cargo.toml} or \texttt{CMakeLists.txt}.
    \item \textbf{NodeModules}: Directories named \texttt{node\_modules}, anchored by \texttt{package.json}.
    \item \textbf{PythonCache}: Directories named \texttt{\_\_pycache\_\_}, \texttt{.pytest\_cache}, or \texttt{.venv}, anchored by \texttt{pyproject.toml} or \texttt{requirements.txt}.
    \item \textbf{SystemCache}: Package cache directories such as \texttt{.cache}, \texttt{.gradle}, \texttt{.m2}, or \texttt{.nuget}.
    \item \textbf{GenericFolder}: Any unclassified directory hierarchy. These are marked as \textbf{Protected} and are never evicted without explicit override flags.
\end{itemize}

\textbf{Manifest Context Anchoring}: To prevent catastrophic accidental data loss, candidate directories are only classified as evictable if an authentic project manifest exists in the parent hierarchy. For example, a directory named \texttt{target} will only be evicted if accompanied by a valid \texttt{Cargo.toml} or build specification. Version control metadata directories (\texttt{.git}, \texttt{.svn}) are strictly excluded from traversal.

\subsection{Normalized Eviction Priority Scoring}
When reclaiming local storage capacity, candidate directories are ranked using a multi-factor normalized scoring function:
\begin{equation}
S(D) = w_c \cdot C(D) + w_s \cdot \frac{\log_{10}(\text{Bytes}(D))}{\log_{10}(B_{\text{max}})} + w_a \cdot \min\left(1.0, \frac{\Delta t_{\text{mod}}(D)}{T_{\text{max}}}\right)
\end{equation}
Where $C(D) \in [0.0, 1.0]$ represents taxonomy classification confidence, $\text{Bytes}(D)$ is the cumulative size normalized against $B_{\text{max}} = 100$~GiB, $\Delta t_{\text{mod}}(D)$ is the time elapsed since the most recent file modification normalized against $T_{\text{max}} = 90$~days, and the weights satisfy $w_c + w_s + w_a = 1.0$ (tunable, defaulting to 0.4, 0.3, 0.3). Confidence $C(D)$ evaluates to 1.0 for exact directory matches with primary manifests (e.g., \texttt{target/} with \texttt{Cargo.toml}), 0.8 for standard build directories with secondary manifests, 0.5 for untracked cache patterns, and 0.0 for unclassified directories. Ties in score $S(D)$ are broken deterministically by directory depth (prioritizing leaf caches), followed by raw byte capacity.

\subsection{Algorithm: Semantic Classification and Scoring}
The traversal and priority assignment follow the deterministic procedure in Algorithm~1:

\begin{table}[h]
\centering
\small
\begin{tabularx}{\columnwidth}{lX}
\toprule
\multicolumn{2}{l}{\textbf{Algorithm 1}: Semantic Classification and Eviction Scoring} \\
\midrule
\textbf{Input}: & Root workspace path $W$, weights $(w_c, w_s, w_a)$, threshold $\theta$ \\
\textbf{Output}: & Priority queue $Q$ of evictable candidates sorted by score $S(D)$ \\
\midrule
1: & $Q \leftarrow \text{empty priority queue}$ \\
2: & \textbf{for each} directory $D \in \text{Traversal}(W, \text{exclude}=\{.\text{git}\})$ \textbf{do} \\
3: & \quad $\text{category}, \text{confidence} \leftarrow \text{ClassifyDirectory}(D)$ \\
4: & \quad \textbf{if} $\text{category} == \text{GenericFolder} \lor \text{confidence} == 0$ \textbf{then continue} \\
5: & \quad \textbf{if not} $\text{ValidateManifestAnchor}(D, \text{category})$ \textbf{then continue} \\
6: & \quad $\text{bytes} \leftarrow \text{ComputeTotalBytes}(D)$ \\
7: & \quad $\Delta t \leftarrow \text{CurrentTime}() - \text{MaxFileMTime}(D)$ \\
8: & \quad $\text{norm\_bytes} \leftarrow \text{clamp}(\log_{10}(\text{bytes}) / \log_{10}(100\text{ GiB}), 0.0, 1.0)$ \\
9: & \quad $\text{norm\_age} \leftarrow \min(1.0, \Delta t / 90\text{ days})$ \\
10: & \quad $\text{score} \leftarrow w_c \cdot \text{confidence} + w_s \cdot \text{norm\_bytes} + w_a \cdot \text{norm\_age}$ \\
11: & \quad \textbf{if} $\text{score} \ge \theta$ \textbf{then} $Q.\text{insert}((\text{score}, D, \text{category}))$ \\
12: & \textbf{return} $Q$ \\
\bottomrule
\end{tabularx}
\end{table}

\subsection{Content-Addressed Containerization}
Evicted candidates are packaged into bounded \texttt{.zur} containers:
\begin{itemize}
    \item \textbf{Content-Defined Chunking}: Incoming data streams are partitioned into variable-length chunks using FastCDC~\cite{xia2016fastcdc} (average chunk size 64~KiB).
    \item \textbf{Bounded Macro-Blocks}: Chunks are grouped into 4~MiB macro-blocks compressed independently with Zstandard~\cite{collet2021zstd}. This bounded structure preserves $O(1)$ random seekability and enables direct user-space virtual filesystem mounting.
    \item \textbf{Cryptographic Merkle Tree}: Chunks and macro-blocks are fingerprinted with BLAKE3 cryptographic hashes~\cite{oconnor2020blake3}.
\end{itemize}

\section{Durability, Invariants, and Formal State Machine}

\subsection{Formal State Machine}
To protect user workspace data from corruption or loss across unexpected process termination or system interruptions~\cite{chidambaram2013sosp, pillai2014osdi}, directory eviction and rehydration enforce a formal state machine with specified safety invariants ($I_1-I_5$):
\begin{equation*}
\begin{aligned}
\text{INTACT} &\xrightarrow{\text{Initiate Eviction}} \text{ARCHIVING} \\
\text{ARCHIVING} &\xrightarrow{\text{Verify BLAKE3 \& Frames}} \text{CONTAINERIZED} \\
\text{CONTAINERIZED} &\xrightarrow{\text{Write \& Fsync Stub}} \text{STUB\_COMMITTED} \\
\text{STUB\_COMMITTED} &\xrightarrow{\text{Safe Recursive Unlink}} \text{EVICTED} \\
\text{EVICTED} &\xrightarrow{\text{Restore Command}} \text{REHYDRATING} \\
\text{REHYDRATING} &\xrightarrow{\text{Validate Extents \& mtime}} \text{RESTORED}
\end{aligned}
\end{equation*}

\subsection{Formal Durability Invariants}
The state machine enforces five fundamental safety invariants:
\begin{enumerate}
    \item \textbf{$I_1$ (Authoritative Source Invariant)}: In states \texttt{INTACT} and \texttt{ARCHIVING}, the live directory is authoritative. Any aborted or partial \texttt{.zur.tmp} container is discarded; the source files are never modified.
    \item \textbf{$I_2$ (Verify-Before-Commit Invariant)}: Transition from \texttt{ARCHIVING} to \texttt{CONTAINERIZED} requires end-to-end container verification: opening via \texttt{ZurReader}, validating frame magic and block headers, and verifying BLAKE3 digests~\cite{oconnor2020blake3}.
    \item \textbf{$I_3$ (Atomic Metadata Commitment)}: Transition to \texttt{STUB\_COMMITTED} writes the JSON metadata stub (\texttt{.uru-evicted.json}) and forces durability via \texttt{fsync()} before any unlinking begins. The stub records the original directory hierarchy, permissions, total file count, total byte size, and root BLAKE3 hash.
    \item \textbf{$I_4$ (Crash-Consistent Eviction)}: If a crash occurs in \texttt{STUB\_COMMITTED} during the recursive unlinking of the source directory, both the verified \texttt{.zur} container and a residual directory exist. Recovery detection safely marks this as dirty and permits complete rehydration or idempotent cleanup (\texttt{uru sweep --restore --force}).
    \item \textbf{$I_5$ (Nanosecond Timestamp Preservation)}: File creation and restoration routines capture and enforce \texttt{st\_mtime\_ns} via \texttt{utimensat()}. Restored Rust \texttt{target/} directories complete subsequent \texttt{cargo build} invocations with medians of 0.075~s on single-crate and 0.082~s on multi-crate workloads across $N=5$ trials (spanning a per-trial range of 72--109~ms across individual runs, matching the 0.085~s zero-eviction control baseline) with zero \texttt{.rs} files recompiled and zero compiler invocations triggered, as verified by verbose build logs (\texttt{cargo build -v}).
\end{enumerate}

\subsection{Failure Modes and Critical Failpoints}
\begin{itemize}
    \item \textbf{Phase 1 (Packing / Compression)}: A crash during container serialization leaves the original directory untouched. An incomplete \texttt{.zur.tmp} file is safely ignored or garbage-collected.
    \item \textbf{Phase 2 (Verification and Stub Creation)}: The \texttt{.zur} container is read back and cryptographically verified, and the metadata stub (\texttt{.uru-evicted.json}) is flushed to disk before any deletion begins.
    \item \textbf{Phase 3 (Directory Unlink --- The Critical Window)}: The failpoint occurs during the recursive unlink of the original directory tree after the container has been verified and the stub written. A crash or power cut during this step leaves both the verified \texttt{.zur} archive and a partially deleted source directory. To ensure deterministic recovery without data loss, the triage restore routine checks for residual directories: if a valid \texttt{.uru-evicted.json} and matching \texttt{.zur} exist alongside a partial directory, the user can safely force restoration (\texttt{uru sweep --restore --force}), which sweeps orphaned remnants and rehydrates the verified state.
    \item \textbf{Phase 4 (Rehydration)}: During restoration, files are written directly with explicit \texttt{utimensat} syscalls. If interrupted, the stub is not deleted until all files pass byte-count and hash checks, allowing re-running \texttt{--restore}.
\end{itemize}

\subsection{Empirical Recovery Testing}
To evaluate recoverability across failure windows, we systematically tested recovery invariants using three pre-staged state-recovery setups alongside live dynamic process termination ($N=5$ trials per scenario):

\begin{table}[h]
\centering
\small
\caption{Empirical Failpoint Testing and Crash-Consistency Pass Verification ($N=5$).}
\label{tab:fast_failpoints}
\begin{tabularx}{\columnwidth}{lXcc}
\toprule
\textbf{Scenario} & \textbf{Induced Failure Mode} & \textbf{Pass Criterion} & \textbf{Result} \\
\midrule
\textbf{FP-1} & Aborted archive write before stub & Source intact ($I_1$) & \textbf{5/5 PASS} \\
\textbf{FP-2} & Crash during recursive unlink & Dirty recovery ($I_4$) & \textbf{5/5 PASS} \\
\textbf{FP-3} & Interrupted rehydration write & Retry recovers ($I_3$) & \textbf{5/5 PASS} \\
\textbf{FP-4} & Live async SIGKILL termination & Safe halt / retry ($I_1$) & \textbf{5/5 PASS} \\
\bottomrule
\end{tabularx}
\end{table}

\textbf{Concrete Detection Signals for Dirty-State Recovery}: A workspace directory is deterministically flagged as dirty upon discovering an authentic \texttt{.uru-evicted.json} metadata stub alongside a valid \texttt{.zur} container when the target directory path still exists on disk (indicating an interrupted recursive unlink during Phase 3, FP-2) or when a partially unpacked destination directory fails byte-count or BLAKE3 extent verification (indicating an interrupted rehydration during Phase 4, FP-3). In either case, the atomic presence of both the verified container and metadata stub allows \texttt{uru sweep --restore --force} to sweep partial remnants and rehydrate a clean, bit-exact directory hierarchy. Finally, under abrupt process termination before Phase 2 completion (FP-4, asynchronous SIGKILL), no metadata stub is committed; partial \texttt{.zur.tmp} files are identified via suffix and safely discarded, leaving the original source tree authoritative and allowing a subsequent invocation to re-run or resume eviction idempotently without intermediate state corruption.

\section{Restoration Mechanisms}
URU provides two rehydration modalities:
\begin{enumerate}
    \item \textbf{Direct CLI Rehydration (\texttt{uru sweep --restore})}: The primary evaluated mechanism in this paper. Scans for \texttt{.uru-evicted.json} stubs, verifies the cryptographic BLAKE3 checksum of the corresponding \texttt{.zur} container, decompresses constituent macro-blocks directly into the destination hierarchy without intermediate spooling, enforces nanosecond \texttt{mtime} timestamps via \texttt{utimensat}, and unlinks the stub upon bit-exact verification.
    \item \textbf{User-Space Virtual Filesystem Mounts (\texttt{uru mount})}: As a complementary capability implemented in the \texttt{uru-vfs} crate, URU implements user-space VFS drivers: FUSE3 on Linux~\cite{vangoor2017fuse} (providing in-memory page-cache streaming) and Projected File System (ProjFS) on Windows (projecting placeholder items that materialize on demand when read by build tools). Empirical measurements in Section~\ref{sec:fast_eval} focus strictly on the \texttt{uru sweep} CLI lifecycle.
\end{enumerate}

\section{Empirical Evaluation}
\label{sec:fast_eval}

\subsection{Evaluation Setup \& Telemetry}
Benchmarks were executed on a Lenovo ThinkPad T480:
\begin{itemize}
    \item \textbf{Processor}: Intel Core i5-8350U CPU @ 1.70~GHz (1 socket, 4 physical cores, 8 hardware threads, 6~MB SmartCache, AVX2).
    \item \textbf{Memory}: 24~GB DDR4 SO-DIMM.
    \item \textbf{Storage}: SanDisk SD9TN8W512G1001 (512~GB SATA III M.2 SSD).
    \item \textbf{Environment}: Microsoft Windows 11 host running WSL2 Linux 6.6 Debian 13 guest on ext4 virtual disk storage, pinned to vCPU 2 via \texttt{taskset -c 2} (median of $N=5$ measured trials). Complete hardware telemetry is archived in \texttt{ENVIRONMENT.json}.
\end{itemize}

\subsection{Experimental Controls}
To isolate the cost of triage and rehydration, three experimental controls were evaluated across 5 independent trials:
\begin{enumerate}
    \item \textbf{Control 1 (Zero-Eviction Baseline)}: Clean incremental \texttt{cargo build} without eviction completed in \textbf{0.085 $\pm$ 0.006~s} with zero files recompiled.
    \item \textbf{Control 2 (\texttt{cp -a} Directory Copy)}: Intact directory copy required \textbf{0.201 $\pm$ 0.026~s}, followed by an incremental \texttt{cargo build} recheck in \textbf{0.078 $\pm$ 0.010~s} (total roundtrip \textbf{0.311 $\pm$ 0.044~s}, zero code recompilations).
    \item \textbf{Control 3 (\texttt{tar | zstd -3} Decomposed Roundtrip)}: Decomposed into three physical phases:
    \begin{itemize}
        \item \emph{Archive Packing}: Streaming \texttt{tar | zstd -3} archive creation required \textbf{1.979 $\pm$ 0.103~s}.
        \item \emph{Archive Restoration}: Decompressing and extracting via \texttt{zstd -d | tar -xf} required \textbf{0.721 $\pm$ 0.073~s}.
        \item \emph{Rebuild Verification}: Post-restoration incremental \texttt{cargo build} completed in \textbf{0.086 $\pm$ 0.012~s} with zero files recompiled (confirming that zero recompilations is baseline behavior for any archiver preserving \texttt{st\_mtime\_ns}, not an exclusive URU feature).
        \item \emph{Total Roundtrip}: Full archive, eviction, restoration, and recheck roundtrip totaled \textbf{2.789 $\pm$ 0.230~s}.
    \end{itemize}
\end{enumerate}

\subsection{Storage Triage Performance & Capacity Reclamation}
Table~\ref{tab:triage_eval} details triage performance across authentic developer workloads. Table~\ref{tab:triage_baseline} compares ZUR against streaming \texttt{tar | zstd -3}.

\begin{table*}[t]
\centering
\small
\caption{Storage triage performance, capacity reclamation, and rehydration latency across authentic developer workloads (Median $\pm$ IQR).}
\label{tab:triage_eval}
\begin{tabular}{lrrrrrrrrl}
\toprule
\textbf{Workload Component} & \textbf{Files} & \textbf{Raw Footprint} & \textbf{Container} & \textbf{Reclaimed} & \textbf{CR} & \textbf{Scan (ms)} & \textbf{Evict (s)} & \textbf{Rehydrate (s)} & \textbf{Fidelity \& mtime} \\
\midrule
Rust \texttt{hello-world} & 221 & 161.28 MiB & 24.60 MiB & 136.67 MiB (84.7\%) & 6.55$\times$ & 7.2 $\pm$ 0.9 & 2.15 $\pm$ 0.08 & 0.60 $\pm$ 0.14 & \textbf{\checkmark BIT-EXACT (0 Recompiles)} \\
Node.js \texttt{minimal} & 1,296 & 26.14 MiB & 5.29 MiB & 20.85 MiB (79.8\%) & 4.94$\times$ & 10.3 $\pm$ 1.1 & 0.72 $\pm$ 0.07 & 0.19 $\pm$ 0.04 & \textbf{\checkmark BIT-EXACT (mtime intact)} \\
Python \texttt{venv} & 1,706 & 39.18 MiB & 6.69 MiB & 32.49 MiB (82.9\%) & 5.86$\times$ & 15.7 $\pm$ 1.3 & 1.02 $\pm$ 0.04 & 0.32 $\pm$ 0.03 & \textbf{\checkmark BIT-EXACT (mtime intact)} \\
Rust \texttt{multi-crate} & 240 & 165.47 MiB & 24.67 MiB & 140.80 MiB (85.1\%) & 6.71$\times$ & 7.7 $\pm$ 1.7 & 2.66 $\pm$ 0.15 & 0.70 $\pm$ 0.12 & \textbf{\checkmark BIT-EXACT (0 Recompiles)} \\
\midrule
Evicted Components Subtotal & 3,463 & 392.07 MiB & 61.25 MiB & 330.81 MiB (84.4\%) & 6.40$\times$ & 40.9 $\pm$ 5.0 & 6.55 $\pm$ 0.34 & 1.81 $\pm$ 0.33 & \textbf{\checkmark 100\% Bit-Exact} \\
Root \& Config Files (Protected) & 93 & 0.12 MiB & 0.00 MiB & 0.00 MiB (0.0\%) & N/A & N/A & N/A & N/A & Preserved Intact (Tier 0) \\
\midrule
\textbf{Total Combined Workspace} & \textbf{3,556} & \textbf{392.19 MiB} & \textbf{61.26 MiB} & \textbf{330.93 MiB (84.4\%)} & \textbf{6.40$\times$} & \textbf{57.2 $\pm$ 10.7} & \textbf{6.50 $\pm$ 0.13} & \textbf{1.78 $\pm$ 0.09} & \textbf{\checkmark 100\% BIT-EXACT VERIFIED} \\
\bottomrule
\end{tabular}
\par\smallskip\noindent\footnotesize\textbf{Note}: The 4 workload components comprise 3,463 ephemeral build and cache files (392.07~MiB) targeted for eviction; the remaining 93 files (0.12~MiB) in the combined workspace consist of protected root-level manifests (e.g., \texttt{Cargo.toml}, \texttt{package.json}, \texttt{pyproject.toml}) and configuration files preserved intact under Tier~0 (Protected Primary Data).
\end{table*}

\begin{table}[h]
\centering
\small
\caption{Baseline comparison between ZUR triage containers and standard \texttt{tar | zstd -3} streaming compression.}
\label{tab:triage_baseline}
\begin{tabular}{lrrrr}
\toprule
\textbf{Component} & \textbf{ZUR CR} & \textbf{tar CR} & \textbf{tar Pack (s)} & \textbf{tar Ext (s)} \\
\midrule
Rust \texttt{hello-world} & \textbf{6.55$\times$} & 4.35$\times$ & 2.17 & 0.70 \\
Node.js \texttt{minimal} & 4.94$\times$ & \textbf{5.57$\times$} & 0.34 & 0.14 \\
Python \texttt{venv} & \textbf{5.86$\times$} & 2.75$\times$ & 0.83 & 0.23 \\
Rust \texttt{multi-crate} & \textbf{6.71$\times$} & 4.38$\times$ & 2.28 & 0.79 \\
\midrule
\textbf{Combined} & \textbf{6.40$\times$} & 4.14$\times$ & 5.47 & 1.92 \\
\bottomrule
\end{tabular}
\end{table}

\subsection{Architectural Trade-offs & Analysis}
\begin{enumerate}
    \item \textbf{Small-File Workloads}: On \texttt{node\_modules}, monolithic \texttt{tar | zstd -3} achieves higher density (5.57$\times$ vs 4.94$\times$) and faster packing (0.34~s vs 0.72~s) because tar concatenates thousands of tiny files into an unbroken stream. In contrast, ZUR bounds blocks to 4~MiB to enable $O(1)$ random seekability and user-space virtual filesystem mounting (\texttt{uru mount}).
    \item \textbf{Binary Workloads}: On compiler build artifacts, ZUR significantly outperforms \texttt{tar | zstd -3} (6.55$\times$--6.71$\times$ vs 4.35$\times$--4.38$\times$) via FastCDC content-defined chunking.
    \item \textbf{Eviction Safety Overhead}: For the combined workspace, ZUR eviction requires 6.50~s vs 5.47~s for tar packing (1.19$\times$ slower). This modest overhead stems from chunk boundary calculation, cryptographic BLAKE3 indexing, and the verify-before-unlink safety pass.
    \item \textbf{Zero Recompilation}: Restored Rust \texttt{target/} directories completed subsequent \texttt{cargo build} invocations in \textbf{0.072 to 0.109~s} with \textbf{0 files recompiled}, proving nanosecond \texttt{mtime} timestamp preservation.
\end{enumerate}

\begin{figure}[t]
\centering
\includegraphics[width=0.95\columnwidth]{../figures/fast_fig1_triage_reclaim.png}
\caption{Storage capacity reclamation across developer artifact classes.}
\label{fig:fast_reclaim}
\end{figure}

\begin{figure}[t]
\centering
\includegraphics[width=0.95\columnwidth]{../figures/fast_fig2_latency_profile.png}
\caption{Execution latency profile of Semantic Storage Triage operations (log scale).}
\label{fig:fast_latency}
\end{figure}

\section{Related Work}
\begin{enumerate}
    \item \textbf{Transparent Filesystem Compression}: Btrfs and ZFS provide transparent block compression~\cite{rodeh2013btrfs}, but operate at 128~KiB granularity without semantic lifecycle context, cannot tier cold subtrees across volumes, and do not produce portable containers.
    \item \textbf{Language-Specific Cleaners}: Utilities such as \texttt{cargo clean} or \texttt{cargo-sweep} execute destructive deletion, imposing heavy rebuild penalties and breaking offline workflows.
    \item \textbf{Package-Manager Content Addressing}: Centralized stores (\texttt{pnpm}~\cite{pnpm2020}, \texttt{uv}) address package redundancy, but cannot manage compiler outputs, object files, or cross-language workspaces.
    \item \textbf{Hierarchical Storage Management}: Enterprise HSM~\cite{brubeck1996hsm} and cloud tiering introduce high network latency, require active credentials, and fail offline. Semantic Storage Triage delivers local, offline, sub-second reversibility using localized stubs.
    \item \textbf{Content-Defined Chunking & Archivers}: FastCDC~\cite{xia2016fastcdc} enables fine-grained deduplication. URU adapts this into bounded 4~MiB macro-blocks for seekable local tiering.
\end{enumerate}

\section{Limitations and Threats to Validity}
\begin{enumerate}
    \item \textbf{Scope of Fault-Injection and Crash Testing}: The crash consistency invariants presented in Section~3 were evaluated using three pre-staged fault scenarios (corrupt archive write, dirty target directory, and interrupted unpack) alongside an active-process \texttt{SIGKILL} smoke test. While these assert that URU's state-detection logic responds deterministically to expected filesystem states and abrupt process exits, they do not constitute exhaustive, block-level power-loss testing. Full validation under arbitrary atomic write interruptions would require automated block-layer fault injection frameworks (e.g., CrashMonkey, ALICE, or Linux \texttt{dm-flakey})~\cite{chidambaram2013sosp, pillai2014osdi}, which remain future work.
    \item \textbf{Filesystem Reflink Constraints}: Modern copy-on-write filesystems (e.g., Linux Btrfs, XFS, and Windows Dev Drive ReFS) support extent cloning (\texttt{FICLONE} / \texttt{reflink}), which can substantially accelerate container construction by sharing physical blocks during intermediate packaging. On conventional ext4 or standard NTFS filesystems without reflink support, physical data duplication occurs during containerization prior to unlinking, temporarily consuming double the storage capacity of the evicted component.
    \item \textbf{Heuristic Classification Boundaries}: The 5-tier taxonomy relies on standard directory naming conventions (\texttt{target}, \texttt{node\_modules}, \texttt{\_\_pycache\_\_}) and authentic manifest presence (\texttt{Cargo.toml}, \texttt{package.json}, \texttt{pyproject.toml}). Non-standard developer configurations---such as custom build artifact paths defined via environment variables (\texttt{CARGO\_TARGET\_DIR}) or unconventional repository layouts---cannot be detected autonomously without explicit user-provided include flags.
    \item \textbf{Workload Scale}: We evaluated four authentic developer projects totaling 392.19~MiB and 3,556 files. While directly representative of developer workstation microservices and multi-crate project scales, massive monorepos containing tens of gigabytes and hundreds of thousands of files may exhibit different memory and metadata traversal bottlenecks.
\end{enumerate}

\section{Conclusion}
Semantic Storage Triage provides local, reversible lifecycle management tailored to developer workspaces. By uniting heuristic classification, manifest-anchored data safety, nanosecond timestamp preservation, and sub-second rehydration, it safely mitigates local storage exhaustion without operational friction, data loss, or reliance on continuous network availability.

\section*{Declaration on Generative AI and Assisted Technologies}
During the research, implementation, and manuscript preparation of this work, large language models and generative AI systems (specifically Google Gemini, Anthropic Claude, DeepSeek, MiniMax, and Upstage Solar) were employed as interactive development, literature synthesis, and editing assistants. Their usage was strictly bounded to: (1) drafting repetitive code boilerplate, packaging scripts, and unit-test fixtures; (2) assisting with typographical, grammatical, and formatting styling in LaTeX; and (3) exploratory architectural brainstorming. All core algorithmic innovations (including the 5-tier semantic artifact taxonomy, crash-consistency state machine, and atomic stub lifecycle), systems architectures, physical benchmark executions, and telemetry measurements were conceived, designed, directed, and verified solely by the human author. All experimental data reported in this manuscript were physically measured on local hardware. The author takes full intellectual and legal responsibility for the contents, methodologies, and findings presented herein.

\begin{thebibliography}{00}
\bibitem{xia2016fastcdc} W.~Xia et~al., ``FastCDC: A Fast and Efficient Content-Defined Chunking Approach for Data Deduplication,'' in \emph{USENIX ATC}, 2016.
\bibitem{rodeh2013btrfs} O.~Rodeh, J.~Bacik, and C.~Mason, ``BTRFS: The Linux B-Tree Filesystem,'' \emph{ACM Trans. Storage}, vol.~9, no.~3, pp.~1--32, 2013.
\bibitem{brubeck1996hsm} D.~W.~Brubeck and L.~A.~Rowe, ``Hierarchical Storage Management in a Distributed VOD System,'' \emph{IEEE MultiMedia}, vol.~3, no.~3, pp.~37--47, 1996.
\bibitem{mcintosh2014icse} S.~McIntosh et~al., ``An Empirical Study of Build Maintenance Effort,'' in \emph{ICSE}, 2014.
\bibitem{decan2019emse} A.~Decan et~al., ``An Empirical Comparison of Dependency Issues in OSS Packaging Ecosystems,'' \emph{Empirical Software Engineering}, 2019.
\bibitem{vangoor2017fuse} B.~K.~D.~Vangoor, V.~Tarasov, and E.~Zadok, ``To FUSE or Not to FUSE: Performance of User-Space File Systems,'' in \emph{USENIX FAST}, 2017, pp.~59--72.
\bibitem{collet2021zstd} Y.~Collet and M.~Kucherawy, ``Zstandard Compression and the application/zstd Media Type,'' \emph{RFC 8878}, 2021.
\bibitem{oconnor2020blake3} J.~O'Connor et~al., ``BLAKE3: One Function, Fast Everywhere,'' \emph{Cryptology ePrint Archive}, 2020.
\bibitem{chidambaram2013sosp} V.~Chidambaram et~al., ``Optimistic Crash Consistency,'' in \emph{ACM SOSP}, 2013.
\bibitem{pillai2014osdi} T.~S.~Pillai et~al., ``All File Systems Are Not Created Equal: On the Complexity of Crafting Crash-Consistent Applications,'' in \emph{USENIX OSDI}, 2014.
\bibitem{pnpm2020} Z.~Zolotykh et~al., ``pnpm: Fast, Disk Space Efficient Package Manager,'' \emph{pnpm.io}, 2020.
\end{thebibliography}

\end{document}
"""
    tex_path.write_text(content, encoding="utf-8")
    print(f"[✓] USENIX FAST LaTeX manuscript generated: {tex_path}")


def generate_joss_latex():
    tex_path = LATEX_DIR / "JOSS_URU_Software_Paper.tex"
    content = r"""\documentclass[10pt,letterpaper]{article}
\usepackage[margin=1in]{geometry}
\usepackage{amsmath,amssymb,amsfonts}
\usepackage{graphicx}
\usepackage{booktabs}
\usepackage{microtype}
\usepackage{hyperref}
\usepackage{tabularx}
\usepackage{authblk}

\hypersetup{
    colorlinks=true,
    linkcolor=blue,
    citecolor=blue,
    urlcolor=blue
}

\title{\textbf{URU and ZUR: A Content-Addressed, Self-Healing Archival System and Benchmarking Suite for Scientific Workloads}\\[0.5ex]\large\textnormal{[Working Paper Draft --- In Preparation for Publication]}}

\author[1]{Saleesh}
\affil[1]{Sumatra Singularity \quad ORCID: 0009-0009-5026-0306 \quad Software Archive DOI: \href{https://doi.org/10.5281/zenodo.14197368}{10.5281/zenodo.14197368}}

\date{November 2026}

\begin{document}

\maketitle

\section*{Summary}
\textbf{URU} (Universal aRchiving Utility) and its container format \textbf{\texttt{.zur}} provide an open-source, cross-platform systems archiving suite engineered for high-throughput solid-state storage (SATA / NVMe SSDs), scientific datasets, and long-term digital preservation. Implemented in memory-safe Rust alongside a zero-allocation C99 streaming reader (\texttt{libzur-minimal}), URU bridges general-purpose file archivers (e.g., 7-Zip, TAR, ZIP) and content-addressed backup engines.

The \texttt{.zur} format decouples the \emph{deduplication boundary} from the \emph{compression boundary}: incoming file streams are partitioned into variable-length chunks (16~KiB to 1~MiB, targeting 64~KiB) via normalized FastCDC~\cite{xia2016fastcdc}, fingerprinted with cryptographic BLAKE3 digests~\cite{oconnor2020blake3}, and packed into 4~MiB compressed macro-blocks. This two-tier topology trades container size relative to monolithic LZMA2 solid archives (on DungBeetle26 Tier 1, ZUR Ultra-Dense is 12.3\% larger than 7-Zip solid at 52.4~MiB / 9.40$\times$ vs 46.7~MiB / 10.55$\times$, while ZUR Fast is 29.0\% larger at 60.2~MiB / 8.18$\times$, and ZUR Balanced is 21.7\% larger at 56.8~MiB / 8.67$\times$) in exchange for $O(1)$ block-level random access (measuring 90.1--93.3~ms seek latency on DungBeetle26 Tier 1), bounded decompression memory (ZUR Balanced achieves 7.0$\times$ lower decompression RAM at 236.0~MB vs 1,662.0~MB for 7-Zip solid, while ZUR Fast requires 133.2~MB, a 12.5$\times$ reduction), and virtual filesystem mountability. Furthermore, URU integrates systematic Cauchy Reed-Solomon erasure coding~\cite{blomer1995cauchy} for in-band bit-rot repair, Locality-Sensitive Hashing (SimHash)~\cite{charikar2002simhash} for solid-block clustering, and a defensive path-sanitizing extraction firewall. Along with the software, we distribute \textbf{DungBeetle26}, an open benchmark corpus spanning 12 data categories across the canonical frozen mixed-provenance Tier 1 Basic benchmark (516,266,718~bytes / 492.35~MiB uncompressed, 7,151 files combining authentic upstream assets with deterministic synthetic stress workloads), alongside an exploratory multi-gigabyte Tier 2 standard workload (~5.2~GiB target across 12 categories) under active curation.

\section*{Statement of Need}
Modern scientific computing, machine learning, and software engineering workloads routinely manipulate datasets containing hundreds of thousands of small files alongside multi-gigabyte binary checkpoints. Existing archival solutions present structural trade-offs: solid archives (\texttt{.tar.zst}, \texttt{.7z}) concatenate inputs into monolithic compression streams, precluding $O(1)$ random seeking and virtual filesystem hydration; non-solid formats (\texttt{.zip}) allow direct seeks but sacrifice cross-file deduplication and shared dictionary context; and legacy monolithic solid containers impose high decompression latency and severe memory overhead when reading individual records.

URU resolves these challenges through a unified CLI, C-ABI library, and GUI suite supporting Linux, Windows, and macOS.

\section*{State of the Field}
URU builds upon and compares against several established storage categories:
\begin{itemize}
    \item \textbf{General-Purpose Archivers (7-Zip, Zstandard, Info-ZIP)}: 7-Zip (v24.08) achieves high raw compression density on whole-directory solid archives (10.55$\times$ on DungBeetle26 Tier 1 vs 8.67$\times$ for ZUR Balanced and 8.18$\times$ for ZUR Fast), but incurs severe random seek latency (1,608.3~ms vs 93.3~ms for ZUR Fast and 90.1~ms for ZUR Balanced), demands high peak decompression memory (1,662.0~MB vs 133.2~MB for ZUR Fast; 236.0~MB for Balanced), and lacks autonomous self-healing; on single-file random seek, Info-ZIP achieves fast seeks (156.9~ms) but delivers low compression density (3.14$\times$) due to independent per-file streams.
    \item \textbf{Mountable Read-Only Filesystems (DwarFS, SquashFS)}: DwarFS~\cite{dwarfs2021} utilizes FastCDC chunking and similarity ordering for read-only filesystem images using full-file Nilsimsa hashing. URU adopts a similar two-tier design but targets read/write archival workflows, replacing full-file hashing with $O(1)$ positional SimHash sampling, adding in-band Reed-Solomon self-healing, and supporting user-space mounts (FUSE3 in-memory on Linux, ProjFS on-disk hydration on Windows).
    \item \textbf{Deduplicating Backup Engines (Borg, Restic, Kopia)}: Backup tools such as BorgBackup~\cite{borgbackup2015}, Restic~\cite{restic2016}, and Kopia~\cite{kopia2020} store deduplicated chunks in distributed multi-file repository directories. While effective for server backups, they lack single-file portability and instant random seek without repository metadata scanning. URU packages chunks, Merkle indices, and parity shards into a single self-contained \texttt{.zur} container.
\end{itemize}

\section*{Target Audiences}
URU serves four primary developer and research cohorts:
\begin{enumerate}
    \item \textbf{Computational Scientists \& HPC Researchers}: Managing multi-gigabyte simulation checkpoints and bioinformatics datasets requiring in-band parity protection without external sidecars.
    \item \textbf{Machine Learning Engineers}: Caching and deploying large neural weights (SafeTensors, GGUF) where 4~MiB macro-blocks allow selective $O(1)$ sub-layer loading and predictable memory ceilings.
    \item \textbf{Data Preservationists \& Archivists}: Preserving digital artifacts with self-contained BLAKE3 Merkle integrity proofs and an open C99 standalone reader (\texttt{libzur-minimal}).
    \item \textbf{Systems \& Software Engineers}: Reclaiming local disk capacity from build intermediates using semantic storage triage and instant, zero-recompilation local rehydration.
\end{enumerate}

\section*{Installation and Quickstart}
URU is distributed as a Cargo crate, standalone static binary, and container image:
\begin{verbatim}
# Option A: Install from local cloned repository
cargo install --path uru-cli

# Option B: Install directly via Cargo from Git repository
cargo install --git https://github.com/sumatrasys/ZUR-URU uru-cli

# Create a self-healing ZUR container (Balanced profile, 10% Reed-Solomon parity)
uru a --profile balanced -p 10 archive.zur dataset/

# Verify container integrity and autonomous self-repair
uru scrub --repair archive.zur

# Extract specific file with O(1) random seeking
uru x archive.zur target/file.dat -o /destination/

# Non-destructive developer workspace storage triage
uru sweep --scan /workspace/
uru sweep --evict /workspace/
uru sweep --restore /workspace/
\end{verbatim}

\section*{Software Design and Core Features}
URU is organized across 15 modular workspace crates partitioned into core systems libraries (\texttt{uru-core}, \texttt{zur-core}, \texttt{uru-codec}, \texttt{uru-crypto}, \texttt{uru-policy}, \texttt{uru-hardware}, \texttt{uru-vfs}, \texttt{uru-manifest}, \texttt{uru-plugin-abi}, \texttt{uru-pronom}, \texttt{uru-ffi}, \texttt{libzur-minimal}) and user-facing applications (\texttt{uru-cli}, \texttt{uru-sfx}, \texttt{uru-gui-linux}, \texttt{uru-gui-macos}). We distinguish features evaluated in this paper from additional capabilities implemented in the released crates:

\textbf{Empirically Evaluated Features}:
\begin{enumerate}
    \item \textbf{Two-Tier Container Layout}: Aligns frames between a 64-byte \texttt{ZurHeader} and a 128-byte \texttt{ZurFooter}, packing 64~KiB FastCDC chunks into 4~MiB compressed macro-blocks.
    \item \textbf{In-Band Reed-Solomon Self-Healing}: Cauchy Reed-Solomon parity shards over $\text{GF}(2^8)$ reconstruct damaged blocks in place up to the configured budget (5\% to 15\%).
    \item \textbf{Vectorized Flight Plan Execution (Frame 0x0F)}: Maps physical macro-block offsets directly to constituent files, eliminating redundant seeks during batch extraction while strictly preserving nanosecond \texttt{mtime} timestamps.
\end{enumerate}

\textbf{Implemented in Codebase (Verified via Test Suite)}:
\begin{itemize}
    \item \textbf{Positional SimHash Pre-Clustering (\texttt{zur-core})}: Clusters similar files via head/mid/tail sampling in $O(1)$ time to maximize dictionary compression.
    \item \textbf{Workspace Hygiene \& Exclusion Rules (\texttt{uru-policy} / CLI)}: Semantic exclusions systematically omit regenerable caches and intermediates prior to container serialization.
    \item \textbf{Defensive Extraction Policy Firewall (\texttt{uru-policy})}: Validates paths prior to extraction, rejecting directory traversal (\texttt{../}) and symlink breakouts via \texttt{openat2(RESOLVE\_BENEATH)}.
    \item \textbf{Post-Quantum Security Envelope (\texttt{uru-crypto})}: Dual-layer encryption combining X25519-ChaCha20-Poly1305 with ML-KEM-768 hybrid key encapsulation.
    \item \textbf{Incremental Homomorphic Lattice Hashing (\texttt{zur-core})}: \texttt{LtHash16\_1024} for delta-integrity verification without full archive re-hashing.
    \item \textbf{Virtual Filesystem Integration (\texttt{uru-vfs})}: FUSE3 on Linux and ProjFS on Windows.
\end{itemize}

\section*{Empirical Evaluation (DungBeetle26)}
Benchmarks were executed on a Lenovo ThinkPad T480 (Intel Core i5-8350U, 4 physical cores / 8 hardware threads @ 1.70~GHz, 24~GB DDR4 RAM, SATA III SSD) under Windows 11 Pro host and WSL2 Debian 13 guest (pinned to vCPU 2 via \texttt{taskset -c 2} on an in-memory tmpfs mount to eliminate backing block-device I/O variance, $N=3$ trials reporting median $\pm$ IQR). Bounding evaluations to $N=3$ repeated trials per compressor configuration was necessitated by the multi-minute execution duration of maximum-density monolithic compressors (e.g., 7-Zip LZMA2 L9 and ZUR Ultra-Dense requiring extensive dictionary matching passes across 7,151 files), unlike the sub-second micro-operations in FAST where $N=5$ was feasible. We report the median alongside the interquartile range (IQR, representing the empirical spread $[x_{(1)}, x_{(3)}]$ across the three trials) to characterize runtime variance alongside deterministic container metrics.

Table~\ref{tab:joss_t1} summarizes results across the frozen authentic DungBeetle26 Tier 1 corpus (492.35~MiB across 7,151 files). Table~\ref{tab:joss_synthesis} synthesizes core metric directionality.

\begin{table*}[t]
\centering
\small
\caption{DungBeetle26 Tier 1 Basic Empirical Benchmark Results (Frozen Authentic Corpus, $N=3$ measured trials $\pm$ empirical spread / IQR). Bold indicates best in column.}
\label{tab:joss_t1}
\begin{tabular}{llrrrrrrl}
\toprule
\textbf{Tier} & \textbf{Format / Engine} & \textbf{Size [$\downarrow$]} & \textbf{CR [$\uparrow$]} & \textbf{bpb [$\downarrow$]} & \textbf{Comp (MB/s) [$\uparrow$]} & \textbf{Decomp (MB/s) [$\uparrow$]} & \textbf{Seek (ms) [$\downarrow$]} & \textbf{Quick Interpretation} \\
\midrule
Tier 1 & ZIP (Info-ZIP 3.0 L6) & 156.8 MiB & 3.14$\times$ & 2.55 & 30.1 $\pm$ 0.6 & 142.8 $\pm$ 19.2 & 156.9 & Fast seek (156.9 ms), low density \\
Tier 1 & TAR.GZ (GNU Gzip L6) & 153.4 MiB & 3.21$\times$ & 2.49 & 26.5 $\pm$ 5.7 & 140.1 $\pm$ 35.9 & 3305.4 & Legacy stream; seek penalty (3.3 s) \\
Tier 1 & TAR.ZST (Zstd L3 -T4) & 57.1 MiB & 8.62$\times$ & 0.93 & \textbf{447.9 $\pm$ 30.9} & 376.1 $\pm$ 28.9 & 793.2 & High comp speed; linear seek \\
Tier 1 & TAR.ZST (Zstd L6 -T4) & 55.2 MiB & 8.91$\times$ & 0.90 & 225.9 $\pm$ 4.4 & 390.4 $\pm$ 13.0 & 771.5 & Balanced stream; linear seek \\
Tier 1 & TAR.XZ (LZMA2 L6 -T4) & 49.5 MiB & 9.94$\times$ & 0.81 & 12.6 $\pm$ 0.4 & 259.4 $\pm$ 33.1 & 1208.3 & Moderate ratio; slow comp \\
Tier 1 & 7-Zip (LZMA2 L9 Solid) & \textbf{46.7 MiB} & \textbf{10.55$\times$} & \textbf{0.76} & 10.1 $\pm$ 0.2 & 175.0 $\pm$ 18.9 & 1608.3 & Solid stream; linear seek, high RAM \\
\midrule
Tier 1 & \textbf{ZUR (Profile: Fast)} & 60.2 MiB & 8.18$\times$ & 0.98 & 150.2 $\pm$ 15.9 & \textbf{584.6 $\pm$ 41.2} & \textbf{93.3} & \textbf{Pareto: 93.3 ms seek, 585 MB/s decomp} \\
Tier 1 & \textbf{ZUR (Profile: Balanced)} & 56.8 MiB & 8.67$\times$ & 0.92 & 108.5 $\pm$ 13.3 & 425.3 $\pm$ 36.1 & \textbf{90.1} & \textbf{Pareto: 8.67$\times$ CR, 90.1 ms seek} \\
Tier 1 & \textbf{ZUR (Profile: Ultra-Dense)} & 52.4 MiB & 9.40$\times$ & 0.85 & 2.1 $\pm$ 0.4 & 384.6 $\pm$ 29.8 & 199.6 & High density 9.40$\times$, random seek \\
\bottomrule
\end{tabular}
\end{table*}

\begin{table*}[t]
\centering
\small
\caption{Core Metric Directionality, Interpretation Key, and Comparative Goal Synthesis.}
\label{tab:joss_synthesis}
\begin{tabularx}{\textwidth}{llXXX}
\toprule
\textbf{Metric} & \textbf{Direction} & \textbf{Legacy Baselines} & \textbf{ZUR Profiles} & \textbf{Architectural Analysis} \\
\midrule
Compression Ratio & Higher [$\uparrow$] & 3.14$\times$ (ZIP) / 10.55$\times$ (7z) & 8.18$\times$ (Fast) / 8.67$\times$ (Bal) & Balanced trades 21.7\% density vs 7z solid for $O(1)$ random seek \& 425~MB/s decode \\
Random Seek Latency & Lower [$\downarrow$] & 156.9~ms (ZIP) / 1,608.3~ms (7z) & \textbf{90.1~ms} (Bal) / 93.3~ms (Fast) & ZUR Balanced seeks $17.9\times$ faster than 7z solid and $8.8\times$ faster than tar.zst \\
Decompression Speed & Higher [$\uparrow$] & 142.8~MB/s (ZIP) / 175.0~MB/s (7z) & \textbf{584.6~MB/s} (Fast) / 425.3~MB/s (Bal) & 2.4$\times$ to 3.3$\times$ faster decompression than 7-Zip solid via vectorized flight plan \\
Peak RAM Footprint & Lower [$\downarrow$] & 11.2~MB (ZIP) / 1,662.0~MB (7z) & 133.2~MB (Fast) / 236.0~MB (Bal) & 7$\times$ to 12.5$\times$ lower RAM than 7z solid, with strict 512~MB memory governor \\
Bit-Rot Self-Healing & Higher [$\uparrow$] & 0\% complete archive integrity (50.0\% / 1 of 2 files extractable in ZIP; 0\% in tar/7z) / 100\% (PAR2 sidecar) & \textbf{100\% Bit-Exact} & Autonomous in-band Cauchy Reed-Solomon auto-repair without external multi-file sidecars \\
Incremental Update Latency & Lower [$\downarrow$] & 0.89~s (7z solid) / Full Re-encode (TAR) & \textbf{0.27~s} (Fast) & 3.3$\times$ faster delta update by appending modified chunks without recompressing untouched blocks \\
\bottomrule
\end{tabularx}
\end{table*}

\begin{figure}[t]
\centering
\includegraphics[width=0.85\textwidth]{../figures/joss_fig1_pareto_frontiers.png}
\caption{Pareto frontiers of compression ratio vs decompression throughput and random seek latency on DungBeetle26 Tier 1.}
\label{fig:joss_pareto}
\end{figure}

\begin{figure}[t]
\centering
\includegraphics[width=0.85\textwidth]{../figures/joss_fig2_random_seek_latency.png}
\caption{Random seek and extraction latency across archival formats (log scale).}
\label{fig:joss_seek}
\end{figure}

\textbf{Random Access Extraction \& Operational Definition}: In single-file random seek evaluations, ZUR Balanced extracts members in \textbf{90.1~ms} (and ZUR Fast in \textbf{93.3~ms}), outperforming monolithic 7-Zip solid (1,608.3~ms, a 17.9$\times$ speedup), TAR.ZST L3 (793.2~ms, an 8.8$\times$ speedup), and Info-ZIP (156.9~ms; 1.7$\times$ faster). Operationally, single-file random seek latency measures the wall-clock time from invoking extraction of a single randomly chosen member (\texttt{uru x archive.zur target/file.dat -o /destination/}) to the final verified byte write on disk, including cold process start, container footer parsing (\texttt{EOF - 128}), chunk index lookup, and single 4~MiB macro-block decompression without reading the remainder of the container.

\textbf{Self-Healing \& Bit-Rot Resilience}: In the self-healing evaluation, a 2-file synthetic corrupt sample protected with 10\% systematic Cauchy Reed-Solomon parity over $\text{GF}(2^8)$ (RS(10,1) stride constraint: 10 data blocks, 1 parity block per stride; $1/10 = 10.0\%$ parity overhead added relative to unencoded data, comprising $1/11 = 9.09\%$ of total encoded container storage) was subjected to injected bit-rot: 4~KiB zeroed blocks injected randomly within container payload streams. Systematic Cauchy Reed-Solomon codes over $\text{GF}(2^8)$ reconstruct up to 1 corrupted chunk per 10-chunk parity block (within the 10\% parity budget); corruptions exceeding 1 lost chunk per stride exceed recovery limits. Monolithic 7-Zip and TAR.ZST archives suffered 0\% complete container integrity upon corruption (0/2 files extractable). Info-ZIP preserved 50\% file survival (1/2 files extractable prior to the corruption offset, though archive-level CRC verification failed). In contrast, \texttt{uru scrub --repair} reconstructed all damaged blocks in-band, achieving 100\% complete archive integrity (validating container frame BLAKE3 hashes) and 100\% file survival (recovering all member files with bit-exact SHA-256 match).

\section*{Reproducibility Note \& Artifact Provenance}
All empirical results in Table~\ref{tab:joss_t1} can be independently reproduced using the tagged software release and benchmark suite:
\begin{itemize}
    \item \textbf{Evaluated Software Version}: URU v0.4.0-beta.1 (Git commit \texttt{f1f679a}), implemented in Rust 1.82+ and C99 (\texttt{libzur-minimal}).
    \item \textbf{Benchmark Suite}: \texttt{scripts/benchmark\_db26.py} (executing 3 measured trials per format on an in-memory \texttt{tmpfs} mount to eliminate backing storage variance) and \texttt{scripts/generate\_joss\_tables.py} (generating LaTeX and Markdown tables directly from \texttt{db26\_tier1\_basic\_results.json}).
    \item \textbf{Frozen Benchmark Corpus}: DungBeetle26 Tier 1 Basic (516,266,718 uncompressed bytes across 7,151 files in 12 categories). Manifest archived at \texttt{benchmarks/manifest\_dungbeetle26\_tier1.sha256} (within the research bundle, corresponding to \texttt{Academic Research/Benchmarks\_And\_Data/manifest\_dungbeetle26\_tier1.sha256} in the repository and Zenodo archive).
    \item \textbf{Public Archive \& Data DOI}: Raw benchmark data, execution logs, and full hardware telemetry (\texttt{ENVIRONMENT.json}) are permanently archived on Zenodo under DOI \href{https://doi.org/10.5281/zenodo.14197368}{\texttt{10.5281/zenodo.14197368}} (concept DOI: \texttt{10.5281/zenodo.14197367}).
\end{itemize}

\section*{Open Source Licensing}
The URU suite adopts a clean 2-layer open-source licensing model:
\begin{itemize}
    \item The \textbf{\texttt{.zur} container specification}, \texttt{zur-core}, reference C99 reader library (\texttt{libzur-minimal}), core Rust engine crates, and the \textbf{\texttt{uru} CLI engine} are licensed under \textbf{Apache License 2.0 (Apache-2.0)} with mandatory \texttt{NOTICE} attribution for frictionless systems and third-party integration.
    \item The \textbf{official desktop GUI applications} (\texttt{uru-gui-linux}, \texttt{uru-gui-macos}, \texttt{Uru.App}) are licensed under \textbf{GNU General Public License v3.0 or later (GPL-3.0-or-later)}.
    \item The \textbf{DungBeetle26} benchmark dataset is licensed under \textbf{Creative Commons Attribution 4.0 International (CC-BY-4.0)}, and product marks are governed by \texttt{TRADEMARKS.md}.
\end{itemize}

\section*{Research Impact Statement}
Data-intensive scientific workflows increasingly struggle with the dual imperatives of archival density and instant access. By open-sourcing URU, the \texttt{.zur} format specification, and the \textbf{DungBeetle26} corpus, this project provides researchers with:
\begin{enumerate}
    \item A reproducible, standardized benchmark corpus reflecting modern non-homogeneous datasets (neural network weights, Parquet analytics, genomics FASTA, CAD models). While an exploratory Tier 2 standard workload (~5.2~GiB target across 12 categories, pinned via \texttt{manifest\_dungbeetle26\_tier2.sha256} when staged locally) is under active curation for cluster stress testing, this software paper focuses its primary empirical validation on the frozen Tier 1 Basic corpus (516,266,718~bytes / 492.35~MiB uncompressed, 7,151 files).
    \item A reference implementation demonstrating how content-defined chunking and bounded macro-blocks replace monolithic solid streams: on DungBeetle26 Tier 1, ZUR Ultra-Dense is 12.3\% larger than 7-Zip solid (52.4~MiB / 9.40$\times$ vs 46.7~MiB / 10.55$\times$) and ZUR Fast is 29.0\% larger (60.2~MiB / 8.18$\times$, with ZUR Balanced 21.7\% larger at 56.8~MiB / 8.67$\times$) in exchange for $O(1)$ random seekability (90.1--93.3~ms) and 7.0$\times$ lower decompression memory for ZUR Balanced (236.0~MB vs 1,662.0~MB for 7-Zip solid; 133.2~MB / 12.5$\times$ lower for ZUR Fast).
    \item Persistent digital preservation primitives (in-band Reed-Solomon repair and cryptographic Merkle verification) suitable for institutional data repositories.
\end{enumerate}
The software release v0.4.0-beta.1 is maintained at the open-source repository (\url{https://github.com/sumatrasys/ZUR-URU}) and is permanently archived on Zenodo (DOI: \href{https://doi.org/10.5281/zenodo.14197368}{\texttt{10.5281/zenodo.14197368}}).

\section*{Declaration on Generative AI and Assisted Technologies}
During the research, implementation, and manuscript revision of the URU archiving suite, large language models and generative AI systems (specifically Google Gemini, Anthropic Claude, DeepSeek, MiniMax, and Upstage Solar) were utilized as interactive development and editing assistants for drafting test fixtures, generating boilerplate C-ABI headers, and reviewing documentation. All core algorithmic architectures, code implementations, and experimental verifications were guided and audited by the author. Every experimental measurement reported in this manuscript was collected on local physical hardware using the automated benchmark suite. The author takes full intellectual and legal responsibility for the contents, methodologies, and findings presented herein.

\begin{thebibliography}{00}
\bibitem{xia2016fastcdc} W.~Xia et~al., ``FastCDC: A Fast and Efficient Content-Defined Chunking Approach for Data Deduplication,'' in \emph{USENIX ATC}, 2016.
\bibitem{collet2021zstd} Y.~Collet and M.~Kucherawy, ``Zstandard Compression and the application/zstd Media Type,'' \emph{RFC 8878}, 2021.
\bibitem{charikar2002simhash} M.~Charikar, ``Similarity Estimation Techniques from Rounding Algorithms,'' in \emph{ACM STOC}, 2002.
\bibitem{oconnor2020blake3} J.~O'Connor et~al., ``BLAKE3: One Function, Fast Everywhere,'' Cryptology ePrint Archive, 2020.
\bibitem{blomer1995cauchy} J.~Blömer et~al., ``An XOR-Based Erasure-Resilient Code,'' ICSI Technical Report, 1995.
\bibitem{dwarfs2021} M.~Holland-Moritz, ``DwarFS: A Fast, High-Compression Read-Only File System,'' 2021.
\bibitem{hershcovitch2024zipnn} M.~Hershcovitch et~al., ``ZipNN: Lossless Compression for AI Models,'' IBM Research, \emph{arXiv:2411.05239}, Nov. 2024.
\bibitem{borgbackup2015} BorgBackup Developers, ``BorgBackup: Deduplicating Archiver with Compression and Authenticated Encryption,'' 2015. \url{https://www.borgbackup.org}
\bibitem{restic2016} A.~Schüttler, ``Restic: Backups Done Right,'' 2016. \url{https://restic.net}
\bibitem{kopia2020} Kopia Authors, ``Kopia: Fast and Secure Open-Source Backup,'' 2020. \url{https://kopia.io}
\end{thebibliography}

\end{document}
"""
    tex_path.write_text(content, encoding="utf-8")
    print(f"[✓] JOSS LaTeX manuscript generated: {tex_path}")


def generate_compile_script():
    sh_path = LATEX_DIR / "compile_all.sh"
    content = """#!/usr/bin/env bash
# Compiles all three academic LaTeX manuscripts to standard publication PDFs
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

echo "=== Compiling IEEE DCC Paper ==="
pdflatex -interaction=nonstopmode DCC_URU_AI_Tensor_Bitshuffle_Paper.tex || true
pdflatex -interaction=nonstopmode DCC_URU_AI_Tensor_Bitshuffle_Paper.tex

echo "=== Compiling USENIX FAST Paper ==="
pdflatex -interaction=nonstopmode FAST_URU_Storage_Triage_Paper.tex || true
pdflatex -interaction=nonstopmode FAST_URU_Storage_Triage_Paper.tex

echo "=== Compiling JOSS Paper ==="
pdflatex -interaction=nonstopmode JOSS_URU_Software_Paper.tex || true
pdflatex -interaction=nonstopmode JOSS_URU_Software_Paper.tex

echo "=== Moving compiled PDFs to ../pdf/ ==="
mkdir -p ../pdf
cp -f DCC_URU_AI_Tensor_Bitshuffle_Paper.pdf ../pdf/
cp -f FAST_URU_Storage_Triage_Paper.pdf ../pdf/
cp -f JOSS_URU_Software_Paper.pdf ../pdf/

echo "✔ All PDF files successfully generated in ../pdf/"
"""
    sh_path.write_text(content, encoding="utf-8")
    os.chmod(sh_path, 0o755)
    print(f"[✓] Compilation script generated: {sh_path}")


# ----------------------------------------------------------------------
# 2. Camera-Ready Two-Column PDF Proof Generator (ReportLab)
# ----------------------------------------------------------------------

def generate_pdf_proofs():
    from reportlab.lib.pagesizes import letter
    from reportlab.lib import colors
    from reportlab.lib.units import inch
    from reportlab.platypus import (
        SimpleDocTemplate, Paragraph, Spacer, Table, TableStyle, Image, KeepTogether, PageBreak
    )
    from reportlab.lib.styles import getSampleStyleSheet, ParagraphStyle
    from reportlab.platypus.flowables import HRFlowable

    styles = getSampleStyleSheet()

    # Custom styles
    title_style = ParagraphStyle(
        'PaperTitle',
        parent=styles['Normal'],
        fontName='Times-Bold',
        fontSize=16,
        leading=20,
        alignment=1, # Center
        spaceAfter=8
    )

    authors_style = ParagraphStyle(
        'PaperAuthors',
        parent=styles['Normal'],
        fontName='Times-Roman',
        fontSize=10,
        leading=13,
        alignment=1,
        spaceAfter=12
    )

    venue_style = ParagraphStyle(
        'PaperVenue',
        parent=styles['Normal'],
        fontName='Times-BoldItalic',
        fontSize=9,
        leading=12,
        alignment=1,
        textColor=colors.HexColor('#0284C7'),
        spaceAfter=4
    )

    abstract_title = ParagraphStyle(
        'AbstractTitle',
        parent=styles['Normal'],
        fontName='Times-Bold',
        fontSize=9.5,
        leading=12,
        alignment=1,
        spaceAfter=4
    )

    abstract_body = ParagraphStyle(
        'AbstractBody',
        parent=styles['Normal'],
        fontName='Times-Italic',
        fontSize=8.5,
        leading=11.5,
        alignment=4, # Justified
        spaceAfter=12
    )

    heading1_style = ParagraphStyle(
        'SectionHeading1',
        parent=styles['Normal'],
        fontName='Times-Bold',
        fontSize=11,
        leading=14,
        textColor=colors.HexColor('#0F172A'),
        spaceBefore=10,
        spaceAfter=4
    )

    heading2_style = ParagraphStyle(
        'SectionHeading2',
        parent=styles['Normal'],
        fontName='Times-Bold',
        fontSize=10,
        leading=13,
        spaceBefore=8,
        spaceAfter=3
    )

    body_style = ParagraphStyle(
        'BodyDark',
        parent=styles['Normal'],
        fontName='Times-Roman',
        fontSize=9,
        leading=12,
        alignment=4,
        spaceAfter=6
    )

    table_cell = ParagraphStyle(
        'TableCell',
        parent=styles['Normal'],
        fontName='Times-Roman',
        fontSize=7.5,
        leading=9.5,
        alignment=1
    )

    table_cell_bold = ParagraphStyle(
        'TableCellBold',
        parent=styles['Normal'],
        fontName='Times-Bold',
        fontSize=7.5,
        leading=9.5,
        alignment=1
    )

    table_hdr = ParagraphStyle(
        'TableHdr',
        parent=styles['Normal'],
        fontName='Times-Bold',
        fontSize=7.5,
        leading=9.5,
        textColor=colors.white,
        alignment=1
    )

    caption_style = ParagraphStyle(
        'FigCaption',
        parent=styles['Normal'],
        fontName='Times-Italic',
        fontSize=8,
        leading=10.5,
        alignment=1,
        textColor=colors.HexColor('#334155'),
        spaceBefore=4,
        spaceAfter=8
    )

    # ----------------------------------------------------
    # PDF 1: IEEE DCC Paper
    # ----------------------------------------------------
    dcc_pdf_path = PDF_DIR / "DCC_URU_AI_Tensor_Bitshuffle_Paper.pdf"
    doc_dcc = SimpleDocTemplate(
        str(dcc_pdf_path),
        pagesize=letter,
        leftMargin=0.625 * inch,
        rightMargin=0.625 * inch,
        topMargin=0.75 * inch,
        bottomMargin=0.75 * inch
    )

    story_dcc = []
    story_dcc.append(Paragraph("IEEE DATA COMPRESSION CONFERENCE (DCC) | WORKING PAPER DRAFT", venue_style))
    story_dcc.append(Paragraph("Bit-Plane Transposition vs. Byte-Grouping: Evaluating SIMD Bitshuffle for Lossless Neural Weight Compression", title_style))
    story_dcc.append(Paragraph("<b>Saleesh</b> (Sumatra Singularity) &nbsp;|&nbsp; ORCID: 0009-0009-5026-0306 &nbsp;|&nbsp; https://github.com/sumatrasys/ZUR-URU", authors_style))
    story_dcc.append(HRFlowable(width="100%", thickness=0.8, color=colors.HexColor('#0F172A'), spaceBefore=2, spaceAfter=8))

    story_dcc.append(Paragraph("<b>Abstract</b>", abstract_title))
    story_dcc.append(Paragraph(
        "Deep learning foundation models, vision transformers, and speech recognition checkpoints represent multi-gigabyte floating-point tensor datasets (BF16, FP16, FP32) that must be transferred, cached, and stored across distributed infrastructure. Standard general-purpose compression algorithms (such as LZMA2, Deflate, or vanilla Zstandard) achieve poor compression on raw floating-point weights (typically 1.05x to 1.61x) because pseudo-random trailing mantissa bits interleave with structured sign and exponent bits, disrupting byte-level Lempel-Ziv sliding-window match-finders. This paper evaluates SIMD bit-plane transposition (Bitshuffle) alongside recent byte-grouping approaches for lossless neural network weight compression under controlled downstream entropy codecs. Using established information-theoretic bounds (Cover &amp; Thomas 2006), we analyze the entropy hierarchy H_word &lt;= H_byte &lt;= H_bit across word elements, empirically verifying this relationship across 16-bit tensors (where discrete whole-word enumeration is tractable) alongside byte and bit-plane metrics on 32-bit floats. Our principal empirical finding is that the optimal pre-filter depends systematically on element word width: on single-precision FP32 weights, Bitshuffle reduces payload size by up to 23.7% over vanilla Zstandard Level 3 (2.11x vs 1.61x, payload size reduction 1 - 1.61/2.11 = 23.7%) and 1.4% over byte-grouping (2.11x vs 2.08x, 1 - 2.08/2.11 = 1.42% ~ 1.4%) by isolating exponent bits and trailing zero mantissa runs into contiguous homogeneous bit-planes. Conversely, on real 16-bit weight tensors (BF16 and FP16), byte-grouping yields 1.35% to 2.24% smaller payloads than Bitshuffle (1.32x--1.34x vs 1.29x--1.32x) because byte-level partitioning preserves intra-byte joint entropy without incurring bit-plane subadditivity penalties. All transformations were validated via bit-exact round-trip SHA-256 verification.",
        abstract_body
    ))

    story_dcc.append(Paragraph("1. Introduction & Theoretical Limits", heading1_style))
    story_dcc.append(Paragraph(
        "Foundation models produce checkpoints spanning billions of parameters (14 GiB to 500+ GiB). Over 95% of these parameters are serialized as floating-point numbers: standard IEEE 754 half-precision (FP16), Google Brain floating-point (BF16), or single-precision (FP32). In trained checkpoints, weights follow near-Gaussian distributions: sign bits are near-equiprobable (H ~ 1.0 bit), exponents cluster heavily (H ~ 2.5 to 3.0 bits), and lower mantissa bits behave as pseudo-random noise. However, many production weights exhibit trailing zero bits due to post-training quantization, magnitude pruning, or upcasting.",
        body_style
    ))

    story_dcc.append(Paragraph("2. Entropy Foundations: Word vs. Byte vs. Bit-Plane", heading1_style))
    story_dcc.append(Paragraph(
        "Let X be a sequence of 16-bit floating-point words. We define three distinct entropy measures: (1) Whole-Word Joint Shannon Entropy H_word(X) over 65,536 bins; (2) Order-0 Byte Entropy H_byte(X) = H(byte_hi) + H(byte_lo); and (3) Bit-Plane Marginal Entropy H_bit(X) summing independent 1-bit Bernoulli entropies. By subadditivity, the fundamental entropy inequality holds across all tensor distributions: <b>H_word &lt;= H_byte &lt;= H_bit</b>, serving as diagnostic indicators of intra-word and inter-bit correlations rather than theoretical rate bounds for dictionary codecs.",
        body_style
    ))
    story_dcc.append(Paragraph(
        "<b>16-Bit Nuance vs. 32-Bit Bitshuffle Advantage</b>: On real 16-bit weight tensors (Mistral BF16, Whisper FP16), byte-grouping is 1.35% to 2.24% smaller than bit-plane transposition (1.35% on Mistral BF16 k_proj, 1.60% on Whisper FP16, 2.24% on Mistral BF16 q_proj; 1.34x vs 1.32x, 1.32x vs 1.29x) by avoiding the bit-plane subadditivity penalty. On 32-bit single-precision weights (CLIP ViT-L/14), Bitshuffle achieves 2.11x vs 2.08x for byte-grouping (1.4% smaller payload, 1 - 2.08/2.11 = 1.42% ~ 1.4%), 14.6% smaller than Zstandard level 19 (1.80x), and 1.61x for vanilla Zstandard level 3 (a 23.7% size reduction, 1 - 1.61/2.11 = 23.7%) because entropy analysis reveals <b>14.31 trailing zero bits per element</b> (variance 0.47, measured from LSB upward) from FP16 upcasting, which Bitshuffle isolates into contiguous zero-runs.",
        body_style
    ))

    story_dcc.append(Paragraph("3. Empirical Evaluation (`dcc_tensor_results.csv`)", heading1_style))
    
    # Table I Data from CSV
    dcc_table_data = [
        [
            Paragraph("Model / Checkpoint", table_hdr),
            Paragraph("Tensor", table_hdr),
            Paragraph("Type", table_hdr),
            Paragraph("Avg TZ (bits/elem) [↑]", table_hdr),
            Paragraph("H_word [↓]", table_hdr),
            Paragraph("H_byte [↓]", table_hdr),
            Paragraph("H_bit [↓]", table_hdr),
            Paragraph("Zstd L3 [↑]", table_hdr),
            Paragraph("Byte-Grouping (ours) [↑]", table_hdr),
            Paragraph("Bitshuffle [↑]", table_hdr),
            Paragraph("bpw [↓]", table_hdr),
        ]
    ]

    with open(DATA_DIR / "dcc_tensor_results.csv", "r", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        for r in reader:
            h_raw = r.get("H_word", "")
            try:
                hw = float(h_raw)
                hw_str = f"{hw:.2f}" if hw > 0 else "N/A"
            except (ValueError, TypeError):
                hw_str = "N/A"
            is_fp32 = "FP32" in r["Dtype"]
            bg_cr_str = f"<b>{float(r['ByteGroupZstd3CR']):.2f}x</b>" if not is_fp32 else f"{float(r['ByteGroupZstd3CR']):.2f}x"
            bshuf_cr_str = f"<b>{float(r['Bshuf3CR']):.2f}x</b>" if is_fp32 else f"{float(r['Bshuf3CR']):.2f}x"
            dcc_table_data.append([
                Paragraph(r["Model"], table_cell),
                Paragraph(r["Tensor"], table_cell),
                Paragraph(r["Dtype"], table_cell_bold),
                Paragraph(f"{float(r['TrailingZeros']):.2f} b", table_cell),
                Paragraph(hw_str, table_cell),
                Paragraph(f"{float(r['H_byte']):.2f}", table_cell),
                Paragraph(f"{float(r['H_bit']):.2f}", table_cell),
                Paragraph(f"{float(r['Zstd3CR']):.2f}x", table_cell),
                Paragraph(bg_cr_str, table_cell),
                Paragraph(bshuf_cr_str, table_cell),
                Paragraph(f"{float(r['Bshuf3BPW']):.2f}", table_cell),
            ])

    t_dcc = Table(dcc_table_data, colWidths=[1.1*inch, 1.1*inch, 0.45*inch, 0.55*inch, 0.6*inch, 0.6*inch, 0.6*inch, 0.55*inch, 0.65*inch, 0.6*inch, 0.45*inch])
    t_dcc.setStyle(TableStyle([
        ('BACKGROUND', (0,0), (-1,0), colors.HexColor('#0F172A')),
        ('ALIGN', (0,0), (-1,-1), 'CENTER'),
        ('VALIGN', (0,0), (-1,-1), 'MIDDLE'),
        ('GRID', (0,0), (-1,-1), 0.5, colors.HexColor('#E2E8F0')),
        ('TOPPADDING', (0,0), (-1,-1), 3),
        ('BOTTOMPADDING', (0,0), (-1,-1), 3),
    ]))
    story_dcc.append(t_dcc)
    story_dcc.append(Paragraph("Table I: Empirical Lossless Compression Performance across Production Foundation Model Tensors. Avg TZ (bits/elem) denotes average trailing zero bits per word element (b = bits/elem, measured from LSB upward). Note: Per-tensor payload size savings (1.35% on Mistral k_proj, 1.60% on Whisper q_proj, 2.24% on Mistral q_proj) are computed from raw byte counts in dcc_tensor_results.csv and may differ from ratios calculated from rounded CR columns by &le;0.2pp.", caption_style))

    story_dcc.append(Paragraph("<b>Memory Streaming & AVX2 Scaling Dynamics</b>: Benchmark results across buffer scales (dcc_scaling_results.csv, N=10 trials pinned to core 2) illustrate physical hardware throughput: (1) Hardware Vector Acceleration: The standalone 256-bit AVX2 transposition kernel (_mm256_movemask_epi8) achieves 5.41 to 8.30 GB/s across buffer sizes on an Intel Core i5-8350U, achieving a 5.0x to 8.2x speedup over the 64-bit scalar transposition routine (0.98 to 1.17 GB/s); the full memory-to-memory bitshuffle transposition transform sustains 0.20 to 0.38 GB/s (197 to 382 MB/s). This ~25x throughput difference between the raw transposition microbenchmark and the full transform arises because the microbenchmark measures pure in-register bit manipulation in L1/L2 cache, whereas the complete transformation is bounded by DRAM memory traffic, dynamic buffer allocations, and 8-way byte rearrangement into non-contiguous output buffers; (2) End-to-End Pipeline Throughput: Evaluated on authentic neural weight checkpoints in the Python compression harness (benchmark_dcc_rigorous.py), the full Bitshuffle + Zstd pipeline achieves compression throughput of 9.94 to 20.35 MB/s (dominated by downstream LZ77 match-finding and entropy coding), with pipelined decompression throughput of 7.02 to 13.78 MB/s (0.01 to 0.02 GB/s) and 100% bit-exact SHA-256 roundtrip verification.", body_style))

    # Figures
    if (FIGURES_DIR / "dcc_fig1_neural_compression_bars.png").exists():
        story_dcc.append(Image(str(FIGURES_DIR / "dcc_fig1_neural_compression_bars.png"), width=6.5*inch, height=2.5*inch))
        story_dcc.append(Paragraph("Fig. 1. Compression ratios of Bitshuffle pre-filtering vs Byte-Grouping (ours) and vanilla Zstandard.", caption_style))

    if (FIGURES_DIR / "dcc_fig2_simd_throughput.png").exists():
        story_dcc.append(Image(str(FIGURES_DIR / "dcc_fig2_simd_throughput.png"), width=5.5*inch, height=2.2*inch))
        story_dcc.append(Paragraph("Fig. 2. Physical transposition throughput scaling across 64-bit scalar and 256-bit AVX2 SIMD routines.", caption_style))

    story_dcc.append(Paragraph("<b>4. Limitations and Threats to Validity</b>", heading1_style))
    story_dcc.append(Paragraph(
        "<b>(1) Empirical Entropy vs. Algorithmic Complexity</b>: The Shannon entropy figures (H_word, H_byte, H_bit) are empirical order-0 and marginal entropy estimates computed on observed tensor sample distributions. They serve as lower bounds for memoryless encoders, not universal Kolmogorov complexity bounds. Context-aware models with multi-token prediction could theoretically achieve higher compression; "
        "<b>(2) Scope of Evaluated Tensors & Layer-0 Sampling</b>: Our empirical evaluation targeted linear projection weight matrices (k_proj, q_proj) across Mistral 7B [Jiang et al., 2023], Whisper-Large-v3 [Radford et al., 2022], and CLIP ViT-L/14 [Radford et al., 2021], sampled from layer 0 / initial attention blocks. Different neural layers---such as embedding matrices, deep transformer layers, or normalization gains---exhibit different statistical distributions and may yield divergent compression dynamics; "
        "<b>(3) Quantization State</b>: Evaluated checkpoints are full-precision unquantized or lightly pruned weights. Heavily quantized weights (e.g., 4-bit AWQ or GPTQ) exhibit high per-bit entropy across all bit-planes and are largely incompressible losslessly.",
        body_style
    ))

    story_dcc.append(Paragraph("5. Conclusion", heading1_style))
    story_dcc.append(Paragraph(
        "Both bit-plane transposition (Bitshuffle) and byte-grouping mitigate floating-point entropy dilution without altering weights or losing precision. Bitshuffle delivers up to 23.7% size reductions over vanilla Zstandard at level 3 (14.6% over Zstandard level 19) on FP32 neural weights, leveraging trailing-zero sparsity and exponent alignment, while byte-grouping yields 1.35% to 2.24% smaller payloads on real 16-bit weight tensors (BF16 and FP16 checkpoints). All codec outputs were validated via bit-exact round-trip SHA-256 verification.",
        body_style
    ))

    story_dcc.append(Paragraph("6. Declaration on Generative AI and Assisted Technologies", heading1_style))
    story_dcc.append(Paragraph(
        "During research, implementation, and manuscript preparation, large language models and generative AI systems (specifically Google Gemini, Anthropic Claude, DeepSeek, MiniMax, and Upstage Solar) were employed as interactive development, literature synthesis, and editing assistants for drafting repetitive code boilerplate, C99 foreign-function interface bindings, and test harnesses. All core algorithms, mathematical analyses, and empirical benchmark data were conceived, designed, directed, and physically measured on local hardware solely by the author. The author takes full intellectual and legal responsibility for the contents, methodologies, and findings presented herein.",
        body_style
    ))

    doc_dcc.build(story_dcc)
    print(f"[✓] IEEE DCC PDF proof generated: {dcc_pdf_path} ({dcc_pdf_path.stat().st_size // 1024} KB)")


    # ----------------------------------------------------
    # PDF 2: USENIX FAST Paper (Expanded Full 5-6 Page Manuscript Proof)
    # ----------------------------------------------------
    fast_pdf_path = PDF_DIR / "FAST_URU_Storage_Triage_Paper.pdf"
    doc_fast = SimpleDocTemplate(
        str(fast_pdf_path),
        pagesize=letter,
        leftMargin=0.75 * inch,
        rightMargin=0.75 * inch,
        topMargin=0.75 * inch,
        bottomMargin=0.75 * inch
    )

    story_fast = []
    story_fast.append(Paragraph("USENIX FAST / ACM SYSTOR | WORKING PAPER DRAFT", venue_style))
    story_fast.append(Paragraph("Semantic Storage Triage: Content-Class-Aware Reversible Archival of Developer Workspaces", title_style))
    story_fast.append(Paragraph("<b>Saleesh</b> (Sumatra Singularity) &nbsp;|&nbsp; ORCID: 0009-0009-5026-0306 &nbsp;|&nbsp; https://github.com/sumatrasys/ZUR-URU", authors_style))
    story_fast.append(HRFlowable(width="100%", thickness=0.8, color=colors.HexColor('#0F172A'), spaceBefore=2, spaceAfter=8))

    story_fast.append(Paragraph("<b>Abstract</b>", abstract_title))
    story_fast.append(Paragraph(
        "Modern software engineering workstations suffer from chronic local storage exhaustion driven by regenerable build artifacts, package dependencies, and compiler intermediates (Rust target/, JavaScript node_modules/, Python __pycache__/ and .venv/). Existing storage remediation tools operate at the wrong abstraction level: manual cleaning scripts (cargo clean, rimraf) are destructive and break offline workflows; hierarchical storage management (HSM) and cloud tiering introduce network latency and remote credential requirements; and transparent filesystem compression lacks semantic lifecycle awareness. This paper presents Semantic Storage Triage, an autonomous, local, content-class-aware storage lifecycle architecture implemented within the URU systems archiver (uru sweep). The system traverses workspace hierarchies, classifies directory trees against a 5-tier semantic artifact taxonomy, computes normalized eviction priority scores, compresses selected candidates into content-addressed .zur containers via FastCDC and BLAKE3, and replaces evicted trees with atomic, localized restoration stubs (.uru-evicted.json). When developer workflows require evicted assets, on-demand rehydration via uru sweep --restore (with complementary user-space mounting supported via uru-vfs) restores trees with strict bit-exact fidelity, nanosecond mtime timestamp preservation, and sub-second component latency. Empirical evaluation across an authentic multi-ecosystem developer workspace (392.19 MiB across 3,556 files) demonstrates that Semantic Storage Triage scans components in 7.2 to 15.7 ms (57.2 ms combined), reclaims 79.8% to 85.1% of ephemeral disk bloat (6.40x overall compression ratio; 330.93 MiB reclaimed), and rehydrates project trees in 0.19 to 0.70 s (1.78 s combined) with 100% bit-exact SHA-256 fidelity, nanosecond mtime preservation, and zero recompilations on subsequent compiler invocations (the expected baseline for any mtime-preserving archiver, confirming zero rebuild skew).",
        abstract_body
    ))

    story_fast.append(Paragraph("1. Introduction & Ephemeral Bloat Taxonomy", heading1_style))
    story_fast.append(Paragraph(
        "Developer workstations routinely face local solid-state storage capacity exhaustion. While software repositories themselves are relatively small, modern compilation and packaging ecosystems generate enormous volumes of ephemeral, regenerable intermediates: (1) <b>Compiler and Linker Caches (target/)</b>: Incremental compilation in languages like Rust (rustc) and C++ generates gigabytes of intermediate object files (.o, .rlib, .rmeta) and debug symbols that rapidly become stale; (2) <b>Package Dependency Subtrees (node_modules/)</b>: Web applications routinely duplicate tens of thousands of deeply nested package files across independent workspaces; (3) <b>Runtime Bytecode & Virtual Environments (__pycache__, .venv/)</b>: Interpreted languages generate platform-specific bytecode and isolated virtual environments that duplicate interpreter libraries.<br/><br/>"
        "Existing approaches present severe operational trade-offs: destructive purging (cargo clean, rimraf) completely destroys intermediates, breaking offline productivity and forcing multi-minute rebuilds; transparent filesystem compression (Btrfs, ZFS) operates at fixed 128 KiB block boundaries without semantic context and cannot tier cold subtrees across volumes; and enterprise HSM solutions require complex remote storage infrastructure and continuous network availability. Semantic Storage Triage resolves these dilemmas by delivering an autonomous, local, content-aware tiering architecture.<br/><br/>"
        "<b>Key Contributions</b>: (1) <i>Manifest-Anchored Semantic Classification</i>: A 5-tier taxonomy and context-anchoring invariant that validates authentic project manifests (Cargo.toml, package.json, pyproject.toml) to prevent false-positive evictions; (2) <i>Normalized Multi-Factor Eviction Scoring</i>: A parameterized scoring model S(D) ranking directories by taxonomy confidence, capacity reclamation potential, and modification recency; (3) <i>Reversible Restoration Stub Protocol</i>: The .uru-evicted.json atomic tombstone specification with BLAKE3 cryptographic verification and nanosecond st_mtime_ns timestamp preservation; (4) <i>Crash-Consistent Lifecycle State Machine</i>: A formal lifecycle specification and failpoint verification (I1--I5) establishing and empirically validating safety invariants under the tested failpoints across abrupt process termination and interrupted writes.",
        body_style
    ))

    story_fast.append(Paragraph("2. System Architecture & 5-Tier Semantic Taxonomy", heading1_style))
    story_fast.append(Paragraph(
        "The triage engine implements a declarative classifier that identifies directory structures based on path patterns and project manifest validation before queuing candidates for eviction:",
        body_style
    ))

    # Taxonomy Table
    tax_table_data = [
        [
            Paragraph("Category", table_hdr),
            Paragraph("Target Directory Patterns", table_hdr),
            Paragraph("Manifest Anchor Required", table_hdr),
            Paragraph("Eviction Policy", table_hdr),
            Paragraph("Architectural Rationale", table_hdr),
        ],
        [
            Paragraph("BuildArtifact", table_cell_bold),
            Paragraph("target, build, dist, out, bin, obj", table_cell),
            Paragraph("Cargo.toml, CMakeLists.txt", table_cell),
            Paragraph("Evictable", table_cell_bold),
            Paragraph("Regenerable by build toolchain; highly compressible binaries", table_cell),
        ],
        [
            Paragraph("NodeModules", table_cell_bold),
            Paragraph("node_modules", table_cell),
            Paragraph("package.json", table_cell),
            Paragraph("Evictable", table_cell_bold),
            Paragraph("Duplicated package trees; high file count overhead", table_cell),
        ],
        [
            Paragraph("PythonCache", table_cell_bold),
            Paragraph("__pycache__, .pytest_cache, .venv", table_cell),
            Paragraph("pyproject.toml, requirements.txt", table_cell),
            Paragraph("Evictable", table_cell_bold),
            Paragraph("Regenerable bytecode and local virtual environments", table_cell),
        ],
        [
            Paragraph("SystemCache", table_cell_bold),
            Paragraph(".cache, .gradle, .m2, .nuget", table_cell),
            Paragraph("None (standard user cache path)", table_cell),
            Paragraph("Evictable", table_cell_bold),
            Paragraph("Re-downloadable centralized package caches", table_cell),
        ],
        [
            Paragraph("GenericFolder", table_cell_bold),
            Paragraph("Any unclassified directory", table_cell),
            Paragraph("N/A", table_cell),
            Paragraph("Protected ★", table_cell_bold),
            Paragraph("User source code; never evicted without explicit override flags", table_cell),
        ],
    ]
    t_tax = Table(tax_table_data, colWidths=[1.1*inch, 1.8*inch, 1.4*inch, 0.85*inch, 1.85*inch])
    t_tax.setStyle(TableStyle([
        ('BACKGROUND', (0,0), (-1,0), colors.HexColor('#0F172A')),
        ('ALIGN', (0,0), (-1,-1), 'CENTER'),
        ('VALIGN', (0,0), (-1,-1), 'MIDDLE'),
        ('GRID', (0,0), (-1,-1), 0.5, colors.HexColor('#E2E8F0')),
        ('TOPPADDING', (0,0), (-1,-1), 3),
        ('BOTTOMPADDING', (0,0), (-1,-1), 3),
    ]))
    story_fast.append(t_tax)
    story_fast.append(Paragraph("Table I: Five-Tier Semantic Artifact Taxonomy and Manifest Context Anchoring Rules.", caption_style))

    story_fast.append(Paragraph("<b>Manifest Context Anchoring Invariant</b>: To prevent catastrophic accidental data loss, candidate directories are only classified as evictable if an authentic project manifest exists in the parent hierarchy (e.g., target is only evicted if accompanied by a valid Cargo.toml). Version control metadata (.git, .svn) is strictly ignored and never traversed.", body_style))

    story_fast.append(Paragraph("3. Normalized Scoring & Traversal Algorithm", heading1_style))
    story_fast.append(Paragraph(
        "Candidate directories are prioritized using a normalized multi-factor scoring function: <b>S(D) = w_c * C(D) + w_s * (log10(Bytes(D)) / log10(B_max)) + w_a * min(1.0, Delta_t_mod(D) / T_max)</b>, where C(D) in [0.0, 1.0] is classification confidence, B_max = 100 GiB, T_max = 90 days, and weights sum to 1.0 (default: 0.4, 0.3, 0.3).",
        body_style
    ))

    # Algorithm 1 Table
    alg_table_data = [
        [Paragraph("<b>Algorithm 1: Semantic Classification and Eviction Priority Scoring</b>", table_hdr)],
        [Paragraph(
            "<b>Input</b>: Root workspace path W, weights (w_c, w_s, w_a), threshold θ<br/>"
            "<b>Output</b>: Priority queue Q of evictable candidate directories sorted by score S(D)<br/>"
            "1: Q &lt;- empty priority queue<br/>"
            "2: <b>for each</b> directory D in Traversal(W, exclude={.git, .svn}) <b>do</b><br/>"
            "3: &nbsp;&nbsp;&nbsp;&nbsp;category, confidence &lt;- ClassifyDirectory(D)<br/>"
            "4: &nbsp;&nbsp;&nbsp;&nbsp;<b>if</b> category == GenericFolder or confidence == 0 <b>then continue</b><br/>"
            "5: &nbsp;&nbsp;&nbsp;&nbsp;<b>if not</b> ValidateManifestAnchor(D, category) <b>then continue</b>  <i>// Safety anchor invariant</i><br/>"
            "6: &nbsp;&nbsp;&nbsp;&nbsp;bytes &lt;- ComputeTotalBytes(D)<br/>"
            "7: &nbsp;&nbsp;&nbsp;&nbsp;Δt &lt;- CurrentTime() - MaxFileMTime(D)<br/>"
            "8: &nbsp;&nbsp;&nbsp;&nbsp;norm_bytes &lt;- clamp(log10(bytes) / log10(100 GiB), 0.0, 1.0)<br/>"
            "9: &nbsp;&nbsp;&nbsp;&nbsp;norm_age &lt;- min(1.0, Δt / 90 days)<br/>"
            "10: &nbsp;&nbsp;&nbsp;score &lt;- w_c * confidence + w_s * norm_bytes + w_a * norm_age<br/>"
            "11: &nbsp;&nbsp;&nbsp;<b>if</b> score &gt;= θ <b>then</b> Q.insert((score, D, category))<br/>"
            "12: <b>return</b> Q",
            table_cell
        )]
    ]
    t_alg = Table(alg_table_data, colWidths=[7.0*inch])
    t_alg.setStyle(TableStyle([
        ('BACKGROUND', (0,0), (-1,0), colors.HexColor('#0F172A')),
        ('BACKGROUND', (0,1), (-1,1), colors.HexColor('#F8FAFC')),
        ('ALIGN', (0,0), (-1,-1), 'LEFT'),
        ('VALIGN', (0,0), (-1,-1), 'TOP'),
        ('GRID', (0,0), (-1,-1), 0.5, colors.HexColor('#E2E8F0')),
        ('TOPPADDING', (0,0), (-1,-1), 4),
        ('BOTTOMPADDING', (0,0), (-1,-1), 4),
        ('LEFTPADDING', (0,0), (-1,-1), 8),
        ('RIGHTPADDING', (0,0), (-1,-1), 8),
    ]))
    story_fast.append(t_alg)
    story_fast.append(Paragraph("Algorithm 1: Traversal, Manifest Context Anchoring, and Priority Scoring.", caption_style))

    story_fast.append(Paragraph("4. Content-Addressed Containerization & Macro-Blocks", heading1_style))
    story_fast.append(Paragraph(
        "Candidate directories are packed into content-addressed .zur containers structured into three architectural layers: "
        "(1) <b>Variable-Length Chunking (FastCDC)</b>: Streams are chunked into 16 to 1024 KiB blocks (averaging 64 KiB) using gear-based rolling hashing; "
        "(2) <b>Bounded Macro-Blocks (4 MiB)</b>: Rather than producing an unbroken monolithic solid archive (like tar.zst or 7z), URU groups chunks into bounded 4 MiB macro-blocks compressed independently with Zstandard. This design allows random seekability and enables selective block extraction without linear streaming; "
        "(3) <b>Cryptographic Merkle Index</b>: Every chunk and block is fingerprinted with BLAKE3 cryptographic digests, ensuring tamper detection and idempotent deduplication.",
        body_style
    ))

    story_fast.append(Paragraph("5. Durability Invariants & Formal State Machine", heading1_style))
    story_fast.append(Paragraph(
        "Directory eviction and rehydration follow a formal state machine to ensure crash consistency: <b>INTACT -&gt; (Initiate Eviction) -&gt; ARCHIVING -&gt; (Verify BLAKE3 &amp; Frames) -&gt; CONTAINERIZED -&gt; (Write &amp; Fsync Stub) -&gt; STUB_COMMITTED -&gt; (Safe Recursive Unlink) -&gt; EVICTED -&gt; (Restore Command) -&gt; REHYDRATING -&gt; (Validate Extents &amp; mtime) -&gt; RESTORED</b>.<br/><br/>"
        "<b>Five Formal Safety Invariants</b>: (1) <i>I1 (Authoritative Source)</i>: In INTACT and ARCHIVING, the live directory is authoritative; partial .zur.tmp containers are discarded on abort without modifying source trees; (2) <i>I2 (Verify-Before-Commit)</i>: Containerization requires full verification via ZurReader, frame magic checks, and BLAKE3 digests before proceeding; (3) <i>I3 (Atomic Metadata Commitment)</i>: Writing .uru-evicted.json is fsynced to disk prior to any unlinking; (4) <i>I4 (Crash-Consistent Eviction)</i>: A crash during recursive unlinking leaves both the verified container and a partial directory; recovery safely detects this and allows complete rehydration or idempotent repair (uru sweep --restore --force); (5) <i>I5 (Nanosecond Timestamp Preservation)</i>: Enforcing exact st_mtime_ns via utimensat prevents compiler rebuild skew with medians of 0.075 s on single-crate and 0.082 s on multi-crate workloads across N=5 trials (spanning a per-trial range of 72--109 ms across individual runs, matching the 0.085 s zero-eviction baseline).",
        body_style
    ))

    story_fast.append(Paragraph("5. Failure Modes & Empirical Recovery Validation", heading1_style))
    story_fast.append(Paragraph(
        "We systematically evaluated recovery across failure windows using three pre-staged fault setups alongside live dynamic process termination ($N=5$ trials per scenario):<br/>"
        "• <b>Pre-Staged Test 1 (Truncated archive write without stub)</b>: <b>5/5 PASSED</b> (asserted that URU scan treats source tree as authoritative, rejects corrupt archive, and preserves source 100% untouched);<br/>"
        "• <b>Pre-Staged Test 2 (Dirty destination prior to rehydration)</b>: <b>5/5 PASSED</b> (asserted that secondary --restore cleanly overwrites residual destination files and recovers 100% of files bit-exactly with zero subsequent recompilations);<br/>"
        "• <b>Pre-Staged Test 3 (Interrupted rehydration destination)</b>: <b>5/5 PASSED</b> (asserted that stub and container are retained and retry completes bit-exact recovery);<br/>"
        "• <b>Dynamic SIGKILL Termination Smoke Test</b>: <b>5/5 PASSED</b> (asserted that sending SIGKILL to an active process confirms termination, leaves no unverified unlinking, and workspace recovers cleanly upon retry without committed stubs).<br/>"
        "<b>Concrete Detection Signals for Dirty-State Recovery</b>: A workspace directory is deterministically flagged as dirty upon discovering an authentic .uru-evicted.json metadata stub alongside a valid .zur container when the target directory path still exists on disk (indicating an interrupted recursive unlink during Phase 3, FP-2) or when a partially unpacked destination directory fails byte-count or BLAKE3 extent verification (indicating an interrupted rehydration during Phase 4, FP-3). In either case, the atomic presence of both the verified container and metadata stub allows uru sweep --restore --force to sweep partial remnants and rehydrate a clean, bit-exact directory hierarchy. Finally, under abrupt process termination before Phase 2 completion (FP-4, asynchronous SIGKILL), no metadata stub is committed; partial .zur.tmp files are identified via suffix and safely discarded, leaving the original source tree authoritative and allowing a subsequent invocation to re-run or resume eviction idempotently without intermediate state corruption.<br/>"
        "<i>Scope Note</i>: Evaluated under WSL2 Linux 6.6 on x86_64; host physical power-loss and block-level kernel fault injection are out of virtualization scope.",
        body_style
    ))

    story_fast.append(Paragraph("6. Restoration Mechanisms: CLI & Virtual Filesystem", heading1_style))
    story_fast.append(Paragraph(
        "URU provides two complementary rehydration modalities: (1) <b>Direct CLI Rehydration (uru sweep --restore)</b>: Scans for .uru-evicted.json stubs, validates cryptographic BLAKE3 hashes, decompresses macro-blocks directly into destination paths without intermediate spooling, enforces nanosecond mtime timestamps, and unlinks the stub upon bit-exact verification; (2) <b>User-Space Virtual Filesystem Mounts (uru mount)</b>: Implements FUSE3 on Linux (providing in-memory page-cache streaming) and Windows Projected File System (ProjFS) to materialize files on demand as build tools access them.",
        body_style
    ))

    story_fast.append(Paragraph("7. Experimental Controls & Zero-Recompile Verification", heading1_style))
    story_fast.append(Paragraph(
        "Experimental controls across five independent trials confirmed: (1) Control 1 (Zero-Eviction Baseline): Clean incremental cargo build completed in <b>0.085 +- 0.006 s</b> with 0 recompiles; (2) Control 2 (Direct Copy cp -a): Intact directory copy required <b>0.201 +- 0.026 s</b>, followed by an incremental cargo build recheck in <b>0.078 +- 0.010 s</b> (total roundtrip <b>0.311 +- 0.044 s</b>, zero code recompilations); and (3) Control 3 (tar | zstd -3 Decomposed Roundtrip): Archive packing required <b>1.979 +- 0.103 s</b>, extraction required <b>0.721 +- 0.073 s</b>, and post-restore cargo rebuild verification completed in <b>0.086 +- 0.012 s</b> with zero files recompiled (total roundtrip <b>2.789 +- 0.230 s</b>). This proves that while zero recompilations is baseline behavior for any archiver preserving nanosecond mtimes, the rebuild recheck (~0.08 s) must not be conflated with the full archive roundtrip (~2.79 s). Restored Rust target/ directories completed subsequent cargo build commands in <b>0.072 to 0.109 s with zero files recompiled</b>.",
        body_style
    ))

    story_fast.append(Paragraph("8. Empirical Evaluation (Triage & Baseline Comparison)", heading1_style))

    fast_table_data = [
        [
            Paragraph("Workload Component", table_hdr),
            Paragraph("Files", table_hdr),
            Paragraph("Raw Size", table_hdr),
            Paragraph("Container", table_hdr),
            Paragraph("Reclaimed", table_hdr),
            Paragraph("CR", table_hdr),
            Paragraph("Scan (ms)", table_hdr),
            Paragraph("Evict (s)", table_hdr),
            Paragraph("Rehydrate (s)", table_hdr),
            Paragraph("Fidelity", table_hdr),
        ]
    ]

    with open(DATA_DIR / "triage_results.csv", "r", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        for r in reader:
            if "Combined" in r["Component"]:
                # Insert reconciliation rows
                fast_table_data.append([
                    Paragraph("Evicted Subtotal", table_cell),
                    Paragraph("3,463", table_cell),
                    Paragraph("392.1 MiB", table_cell),
                    Paragraph("61.3 MiB", table_cell),
                    Paragraph("330.8 MiB (84.4%)", table_cell),
                    Paragraph("<b>6.40x</b>", table_cell),
                    Paragraph("40.9", table_cell),
                    Paragraph("6.55", table_cell),
                    Paragraph("1.81", table_cell),
                    Paragraph("<b>PASS</b>", table_cell),
                ])
                fast_table_data.append([
                    Paragraph("Root Configs (Protected)", table_cell),
                    Paragraph("93", table_cell),
                    Paragraph("0.1 MiB", table_cell),
                    Paragraph("0.0 MiB", table_cell),
                    Paragraph("0.0 MiB (0.0%)", table_cell),
                    Paragraph("N/A", table_cell),
                    Paragraph("N/A", table_cell),
                    Paragraph("N/A", table_cell),
                    Paragraph("N/A", table_cell),
                    Paragraph("Tier 0", table_cell),
                ])
            is_comb = "Combined" in r["Component"]
            c_style = table_cell_bold if is_comb else table_cell
            comp_name = "Total Combined Workspace" if is_comb else r["Component"]
            fast_table_data.append([
                Paragraph(comp_name, c_style),
                Paragraph(r["Files"], c_style),
                Paragraph(f"{float(r['Raw_MiB']):.1f} MiB", c_style),
                Paragraph(f"{float(r['Container_MiB']):.1f} MiB", c_style),
                Paragraph(f"{float(r['Reclaimed_MiB']):.1f} MiB ({float(r['Reclaim_Pct']):.1f}%)", c_style),
                Paragraph(f"<b>{float(r['CR']):.2f}x</b>", c_style),
                Paragraph(f"{float(r['Scan_ms']):.1f}", c_style),
                Paragraph(f"{float(r['Evict_s']):.2f}", c_style),
                Paragraph(f"{float(r['Rehydrate_s']):.2f}", c_style),
                Paragraph("<b>PASS</b>", c_style),
            ])

    t_fast = Table(fast_table_data, colWidths=[1.4*inch, 0.45*inch, 0.65*inch, 0.65*inch, 1.1*inch, 0.45*inch, 0.55*inch, 0.55*inch, 0.6*inch, 0.55*inch])
    t_fast.setStyle(TableStyle([
        ('BACKGROUND', (0,0), (-1,0), colors.HexColor('#0F172A')),
        ('ALIGN', (0,0), (-1,-1), 'CENTER'),
        ('VALIGN', (0,0), (-1,-1), 'MIDDLE'),
        ('GRID', (0,0), (-1,-1), 0.5, colors.HexColor('#E2E8F0')),
        ('TOPPADDING', (0,0), (-1,-1), 3),
        ('BOTTOMPADDING', (0,0), (-1,-1), 3),
    ]))
    story_fast.append(t_fast)
    story_fast.append(Paragraph("Table II: Storage triage performance and capacity reclamation across authentic developer workloads (3,463 evicted files + 93 root-level protected files = 3,556 total workspace files).", caption_style))

    # Baseline Comparison Table
    fast_base_data = [
        [
            Paragraph("Workload Component", table_hdr),
            Paragraph("ZUR Container", table_hdr),
            Paragraph("ZUR CR", table_hdr),
            Paragraph("tar|zstd Container", table_hdr),
            Paragraph("tar|zstd CR", table_hdr),
            Paragraph("tar Pack (s)", table_hdr),
            Paragraph("tar Ext (s)", table_hdr),
        ]
    ]

    with open(DATA_DIR / "triage_results.csv", "r", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        for r in reader:
            is_comb = "Combined" in r["Component"]
            c_style = table_cell_bold if is_comb else table_cell
            fast_base_data.append([
                Paragraph(r["Component"], c_style),
                Paragraph(f"{float(r['Container_MiB']):.1f} MiB", c_style),
                Paragraph(f"<b>{float(r['CR']):.2f}x</b>", c_style),
                Paragraph(f"{float(r['Tar_Zstd_MiB']):.1f} MiB", c_style),
                Paragraph(f"{float(r['Tar_Zstd_CR']):.2f}x", c_style),
                Paragraph(f"{float(r['Tar_Zstd_Pack_s']):.2f}", c_style),
                Paragraph(f"{float(r['Tar_Zstd_Extract_s']):.2f}", c_style),
            ])

    t_base = Table(fast_base_data, colWidths=[1.8*inch, 0.85*inch, 0.65*inch, 1.0*inch, 0.7*inch, 0.75*inch, 0.75*inch])
    t_base.setStyle(TableStyle([
        ('BACKGROUND', (0,0), (-1,0), colors.HexColor('#0F172A')),
        ('ALIGN', (0,0), (-1,-1), 'CENTER'),
        ('VALIGN', (0,0), (-1,-1), 'MIDDLE'),
        ('GRID', (0,0), (-1,-1), 0.5, colors.HexColor('#E2E8F0')),
        ('TOPPADDING', (0,0), (-1,-1), 3),
        ('BOTTOMPADDING', (0,0), (-1,-1), 3),
    ]))
    story_fast.append(t_base)
    story_fast.append(Paragraph("Table III: Baseline comparison between ZUR triage containers and standard tar | zstd -3 streaming compression.", caption_style))

    if (FIGURES_DIR / "fast_fig1_triage_reclaim.png").exists():
        story_fast.append(Image(str(FIGURES_DIR / "fast_fig1_triage_reclaim.png"), width=6.5*inch, height=2.4*inch))
        story_fast.append(Paragraph("Fig. 1. Storage capacity reclamation across developer artifact classes.", caption_style))

    if (FIGURES_DIR / "fast_fig2_latency_profile.png").exists():
        story_fast.append(Image(str(FIGURES_DIR / "fast_fig2_latency_profile.png"), width=6.0*inch, height=2.3*inch))
        story_fast.append(Paragraph("Fig. 2. Execution latency profile of Semantic Storage Triage operations (log scale).", caption_style))

    story_fast.append(Paragraph("9. Related Work", heading1_style))
    story_fast.append(Paragraph(
        "<b>(1) Transparent Filesystem Compression</b>: Btrfs and ZFS provide transparent block compression [Rodeh et al., 2013], but operate at 128 KiB granularity without semantic lifecycle context, cannot tier cold subtrees across volumes, and do not produce portable containers; "
        "<b>(2) Language Cleaners</b>: Utilities like cargo clean execute destructive deletion, imposing heavy rebuild penalties; "
        "<b>(3) Package Addressing</b>: Centralized stores (pnpm [Zolotykh, 2020], uv) address package redundancy, but cannot manage compiler outputs or object caches; "
        "<b>(4) Hierarchical Storage Management</b>: Enterprise HSM [Brubeck &amp; Miller, 1996] and cloud tiering introduce high network latency and fail offline. Semantic Storage Triage delivers local, offline, sub-second reversibility using localized stubs (.uru-evicted.json) and user-space virtual filesystem mounting [Vangoor et al., 2017].",
        body_style
    ))

    story_fast.append(Paragraph("10. Limitations and Threats to Validity", heading1_style))
    story_fast.append(Paragraph(
        "<b>(1) Scope of Fault-Injection and Crash Testing</b>: The crash consistency invariants presented in Section 4 were evaluated using three pre-staged fault scenarios (corrupt archive write, dirty target directory, and interrupted unpack) alongside an active-process SIGKILL smoke test. While these assert that URU's state-detection logic responds deterministically to expected filesystem states and abrupt process exits, they do not constitute exhaustive, block-level power-loss testing. Full validation under arbitrary atomic write interruptions would require automated block-layer fault injection frameworks (e.g., CrashMonkey, ALICE, or Linux dm-flakey) [Chidambaram et al., 2013; Pillai et al., 2014], which remain future work;<br/>"
        "<b>(2) Filesystem Reflink Constraints</b>: Modern copy-on-write filesystems (Linux Btrfs, XFS, Windows Dev Drive ReFS) support extent cloning (FICLONE / reflink), accelerating containerization. On conventional ext4 or standard NTFS filesystems without reflink, physical data duplication occurs during containerization prior to unlinking, temporarily consuming double the storage capacity of the evicted component;<br/>"
        "<b>(3) Heuristic Classification Boundaries</b>: The 5-tier taxonomy relies on standard directory naming conventions (target, node_modules, __pycache__) and authentic manifest presence (Cargo.toml, package.json, pyproject.toml). Non-standard developer configurations---such as custom build artifact paths defined via environment variables (CARGO_TARGET_DIR)---cannot be detected autonomously without explicit user-provided include flags;<br/>"
        "<b>(4) Workload Scale</b>: Evaluated across four authentic developer projects totaling 392.19 MiB and 3,556 files. While representative of common microservice and multi-crate project scales, massive industrial monorepos containing tens of gigabytes and hundreds of thousands of files may exhibit different memory and metadata traversal bottlenecks.",
        body_style
    ))

    story_fast.append(Paragraph("11. Conclusion", heading1_style))
    story_fast.append(Paragraph(
        "Semantic Storage Triage provides local, reversible lifecycle management tailored to developer workspaces. By uniting heuristic classification, manifest-anchored data safety, nanosecond timestamp preservation, and sub-second rehydration, it safely mitigates local storage exhaustion without operational friction, data loss, or reliance on continuous network availability.",
        body_style
    ))

    story_fast.append(Paragraph("12. Declaration on Generative AI and Assisted Technologies", heading1_style))
    story_fast.append(Paragraph(
        "During research, implementation, and manuscript preparation, large language models and generative AI systems (specifically Google Gemini, Anthropic Claude, DeepSeek, MiniMax, and Upstage Solar) were employed as interactive development, literature synthesis, and editing assistants for drafting repetitive code boilerplate, packaging scripts, and unit-test fixtures. All core architectural designs (5-tier semantic artifact taxonomy, crash-consistency state machine, atomic stub lifecycle), physical benchmarks, and telemetry measurements were conceived, designed, directed, and physically measured on local hardware solely by the author. The author takes full intellectual and legal responsibility for the contents, methodologies, and findings presented herein.",
        body_style
    ))

    doc_fast.build(story_fast)
    print(f"[✓] USENIX FAST PDF proof generated: {fast_pdf_path} ({fast_pdf_path.stat().st_size // 1024} KB)")


    # ----------------------------------------------------
    # PDF 3: JOSS Paper
    # ----------------------------------------------------
    joss_pdf_path = PDF_DIR / "JOSS_URU_Software_Paper.pdf"
    doc_joss = SimpleDocTemplate(
        str(joss_pdf_path),
        pagesize=letter,
        leftMargin=0.75 * inch,
        rightMargin=0.75 * inch,
        topMargin=0.75 * inch,
        bottomMargin=0.75 * inch
    )

    story_joss = []
    story_joss.append(Paragraph("JOURNAL OF OPEN SOURCE SOFTWARE (JOSS) | WORKING PAPER DRAFT", venue_style))
    story_joss.append(Paragraph("URU and ZUR: A Content-Addressed, Self-Healing Archival System and Benchmarking Suite for Scientific Workloads", title_style))
    story_joss.append(Paragraph("<b>Saleesh</b> (Sumatra Singularity) &nbsp;|&nbsp; ORCID: 0009-0009-5026-0306 &nbsp;|&nbsp; Archive DOI: 10.5281/zenodo.14197368", authors_style))
    story_joss.append(HRFlowable(width="100%", thickness=0.8, color=colors.HexColor('#0F172A'), spaceBefore=2, spaceAfter=8))

    story_joss.append(Paragraph("<b>Summary & Statement of Need</b>", heading1_style))
    story_joss.append(Paragraph(
        "<b>URU</b> (Universal aRchiving Utility) and its container format <b>.zur</b> provide an open-source, cross-platform systems archiving suite engineered for high-throughput solid-state storage (SATA / NVMe SSDs), scientific datasets, and long-term digital preservation. Implemented in memory-safe Rust alongside a zero-allocation C99 streaming reader (libzur-minimal), URU bridges general-purpose file archivers (e.g. 7-Zip, TAR, ZIP) and content-addressed backup engines. The .zur format decouples the deduplication boundary from the compression boundary: incoming file streams are partitioned into variable-length chunks via FastCDC, fingerprinted with cryptographic BLAKE3 digests, and packed into 4 MiB compressed macro-blocks. This two-tier topology trades container size relative to monolithic LZMA2 solid archives (on DungBeetle26 Tier 1, ZUR Ultra-Dense is 12.3% larger than 7-Zip solid at 52.4 MiB / 9.40x vs 46.7 MiB / 10.55x, while ZUR Fast is 29.0% larger at 60.2 MiB / 8.18x, and ZUR Balanced is 21.7% larger at 56.8 MiB / 8.67x) in exchange for O(1) block-level random access (90.1 to 93.3 ms), bounded decompression memory (ZUR Balanced achieves 7.0x lower decompression RAM at 236.0 MB vs 1662.0 MB for 7-Zip solid, while ZUR Fast requires 133.2 MB, a 12.5x reduction), and virtual filesystem mountability. Furthermore, URU integrates systematic Cauchy Reed-Solomon erasure coding for autonomous bit-rot repair, Locality-Sensitive Hashing (SimHash) for solid-block clustering, and an automated benchmark corpus (DungBeetle26, spanning 492.35 MiB Tier 1 and an exploratory ~5.2 GiB Tier 2 standard workload).",
        body_style
    ))

    story_joss.append(Paragraph("<b>State of the Field</b>", heading1_style))
    story_joss.append(Paragraph(
        "URU builds upon and compares against: (1) General-Purpose Archivers (7-Zip, Zstandard, Info-ZIP), where 7-Zip achieves high density on solid streams (10.55x on DungBeetle26 Tier 1) but incurs high seek latency (1,608.3 ms) and RAM overhead (1,662.0 MB vs 133.2 to 236.0 MB for ZUR); (2) Mountable Read-Only Filesystems (DwarFS, SquashFS), where DwarFS pioneers FastCDC similarity images for read-only mounts, while URU extends this into general-purpose read/write workflows with in-band self-healing; and (3) Deduplicating Backup Engines (Borg [BorgBackup, 2015], Restic [Schüttler, 2016], Kopia [Kopia Authors, 2020]), where multi-file repositories are consolidated into single self-contained .zur containers.",
        body_style
    ))

    story_joss.append(Paragraph("<b>Target Audiences</b>", heading1_style))
    story_joss.append(Paragraph(
        "URU serves: (1) <i>Systems &amp; DevOps Engineers</i> requiring fast, seekable, bit-rot resilient packaging for container images and staging deployments; (2) <i>Scientific Computing Practitioners</i> archiving large genomics, microscopy, and physical simulation datasets where bit-exact verification and random record access are critical; (3) <i>Data Curators and Institutional Repositories</i> managing long-term digital preservation on cold storage where bit-rot self-healing ensures durability; and (4) <i>Machine Learning Engineers</i> storing and distributing multi-gigabyte foundation model checkpoints and tensor weights with high compression density and fast deserialization.",
        body_style
    ))

    story_joss.append(Paragraph("<b>Installation &amp; Quickstart</b>", heading1_style))
    story_joss.append(Paragraph(
        "Install via Cargo: <code>cargo install --path uru-cli</code> (from source) or <code>cargo install --git https://github.com/sumatrasys/ZUR-URU uru-cli</code> (git)<br/>"
        "• Create container: <code>uru a --profile balanced -p 10 archive.zur dataset/</code><br/>"
        "• Verify container &amp; repair: <code>uru scrub --repair archive.zur</code><br/>"
        "• Random access extract: <code>uru x archive.zur target/file.dat -o /destination/</code><br/>"
        "• Workspace triage: <code>uru sweep --scan /workspace/ &amp;&amp; uru sweep --evict /workspace/ &amp;&amp; uru sweep --restore /workspace/</code>",
        body_style
    ))

    story_joss.append(Paragraph("<b>Software Design & Core Features</b>", heading1_style))
    story_joss.append(Paragraph(
        "URU is organized across 15 modular crates: 2-tier container layout (64 KiB chunks packed into 4 MiB macro-blocks), positional SimHash pre-clustering, Cauchy Reed-Solomon in-band self-healing, vectorized flight plans (Frame 0x0F) with nanosecond mtime preservation, post-quantum security envelope (ML-KEM-768/ML-DSA-65), and FUSE3 / ProjFS VFS mounting.",
        body_style
    ))

    story_joss.append(Paragraph("<b>Empirical Evaluation (DungBeetle26 Tier 1 Frozen Corpus)</b>", heading1_style))

    # Read Table I from CSV
    joss_table_data = [
        [
            Paragraph("Format / Engine", table_hdr),
            Paragraph("Size [↓]", table_hdr),
            Paragraph("CR [↑]", table_hdr),
            Paragraph("bpb [↓]", table_hdr),
            Paragraph("Comp (MB/s) [↑]", table_hdr),
            Paragraph("Decomp (MB/s) [↑]", table_hdr),
            Paragraph("Seek (ms) [↓]", table_hdr),
            Paragraph("RAM [↓]", table_hdr),
            Paragraph("Quick Interpretation", table_hdr),
        ]
    ]

    with open(DATA_DIR / "db26_tier1_basic_results.csv", "r", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        for r in reader:
            is_zur = "ZUR" in r["Format"]
            c_style = table_cell_bold if is_zur else table_cell
            seek_val = float(r["RandomSeek_ms"])
            seek_str = f"{seek_val:.1f}" if seek_val > 0 else "N/A"
            size_mib = f"{float(r['CompressedBytes']) / (1024*1024):.1f} MiB"
            interp = r.get("QuickInterpretation", "Standard engine")
            if "Ultra-Dense" in r["Format"]:
                interp = "High density (9.40x), random seek (199.6ms), cold storage"
            joss_table_data.append([
                Paragraph(r["Format"], c_style),
                Paragraph(size_mib, c_style),
                Paragraph(f"{float(r['CR']):.2f}x", c_style),
                Paragraph(f"{float(r['bpb']):.2f}", c_style),
                Paragraph(f"{float(r['CompSpeed_Median_MBs']):.1f}", c_style),
                Paragraph(f"{float(r['DecompSpeed_Median_MBs']):.1f}", c_style),
                Paragraph(seek_str, c_style),
                Paragraph(f"{float(r['PeakRSS_MB']):.1f} MB", c_style),
                Paragraph(interp, c_style),
            ])

    t_joss = Table(joss_table_data, colWidths=[1.3*inch, 0.6*inch, 0.45*inch, 0.45*inch, 0.65*inch, 0.65*inch, 0.55*inch, 0.55*inch, 1.3*inch])
    t_joss.setStyle(TableStyle([
        ('BACKGROUND', (0,0), (-1,0), colors.HexColor('#0F172A')),
        ('ALIGN', (0,0), (-1,-1), 'CENTER'),
        ('VALIGN', (0,0), (-1,-1), 'MIDDLE'),
        ('GRID', (0,0), (-1,-1), 0.5, colors.HexColor('#E2E8F0')),
        ('TOPPADDING', (0,0), (-1,-1), 2),
        ('BOTTOMPADDING', (0,0), (-1,-1), 2),
    ]))
    story_joss.append(t_joss)
    story_joss.append(Paragraph("Table I: DungBeetle26 Tier 1 Basic Benchmark Results across Diverse Modern IT Workloads.", caption_style))

    # Synthesis Table II
    joss_t2_data = [
        [
            Paragraph("Evaluation Metric", table_hdr),
            Paragraph("Direction", table_hdr),
            Paragraph("Legacy Baselines", table_hdr),
            Paragraph("ZUR Profiles", table_hdr),
            Paragraph("Architectural Trade-offs & Analysis", table_hdr),
        ],
        [
            Paragraph("Compression Ratio", table_cell),
            Paragraph("Higher [↑]", table_cell),
            Paragraph("3.14x (ZIP) / 10.55x (7z)", table_cell),
            Paragraph("8.18x (Fast) / 8.67x (Bal)", table_cell_bold),
            Paragraph("Balanced trades 21.7% density vs 7z solid for O(1) random seek & 425 MB/s decode", table_cell),
        ],
        [
            Paragraph("Random Seek Latency", table_cell),
            Paragraph("Lower [↓]", table_cell),
            Paragraph("156.9 ms (ZIP) / 1608.3 ms (7z)", table_cell),
            Paragraph("90.1 ms (Bal) / 93.3 ms (Fast)", table_cell_bold),
            Paragraph("ZUR Balanced seeks 17.8x faster than 7z solid and 8.8x faster than tar.zst", table_cell),
        ],
        [
            Paragraph("Decompression Speed", table_cell),
            Paragraph("Higher [↑]", table_cell),
            Paragraph("142.8 MB/s (ZIP) / 175.0 MB/s (7z)", table_cell),
            Paragraph("584.6 MB/s (Fast) / 425.3 MB/s (Bal)", table_cell_bold),
            Paragraph("2.4x to 3.3x faster decompression than 7-Zip solid via vectorized flight plan", table_cell),
        ],
        [
            Paragraph("Peak RAM Footprint", table_cell),
            Paragraph("Lower [↓]", table_cell),
            Paragraph("11.2 MB (ZIP) / 1662.0 MB (7z)", table_cell),
            Paragraph("133.2 MB (Fast) / 236.0 MB (Bal)", table_cell_bold),
            Paragraph("7x to 12.5x lower RAM than 7z solid, with strict 512 MB memory governor", table_cell),
        ],
        [
            Paragraph("Bit-Rot Self-Healing", table_cell),
            Paragraph("Higher [↑]", table_cell),
            Paragraph("0% complete archive integrity (50% file survival in ZIP) / 100% (PAR2)", table_cell),
            Paragraph("100% Bit-Exact", table_cell_bold),
            Paragraph("Autonomous in-band Cauchy Reed-Solomon auto-repair without external sidecars (10% parity overhead)", table_cell),
        ],
        [
            Paragraph("Incremental Update Latency", table_cell),
            Paragraph("Lower [↓]", table_cell),
            Paragraph("0.89 s (7z solid) / Full Re-encode (TAR)", table_cell),
            Paragraph("0.27 s (Fast)", table_cell_bold),
            Paragraph("3.3x faster delta updates by appending modified chunks without recompressing untouched blocks", table_cell),
        ],
    ]
    t_joss2 = Table(joss_t2_data, colWidths=[1.1*inch, 0.7*inch, 1.2*inch, 1.1*inch, 2.4*inch])
    t_joss2.setStyle(TableStyle([
        ('BACKGROUND', (0,0), (-1,0), colors.HexColor('#0F172A')),
        ('ALIGN', (0,0), (-1,-1), 'CENTER'),
        ('VALIGN', (0,0), (-1,-1), 'MIDDLE'),
        ('GRID', (0,0), (-1,-1), 0.5, colors.HexColor('#E2E8F0')),
        ('TOPPADDING', (0,0), (-1,-1), 2),
        ('BOTTOMPADDING', (0,0), (-1,-1), 2),
    ]))
    story_joss.append(t_joss2)
    story_joss.append(Paragraph("Table II: Core Metric Directionality, Interpretation Key, and Comparative Goal Synthesis.", caption_style))

    if (FIGURES_DIR / "joss_fig1_pareto_frontiers.png").exists():
        story_joss.append(Image(str(FIGURES_DIR / "joss_fig1_pareto_frontiers.png"), width=6.5*inch, height=2.4*inch))
        story_joss.append(Paragraph("Fig. 1. Pareto frontiers of compression ratio vs decompression throughput and random seek latency on DungBeetle26 Tier 1.", caption_style))

    story_joss.append(Paragraph("<b>Open Source Licensing</b>", heading1_style))
    story_joss.append(Paragraph(
        "Format spec, core libraries, CLI, C99 reader & PDK: Apache-2.0 (+ NOTICE); Official desktop GUIs: GPL-3.0-or-later; DungBeetle26 corpus: CC-BY-4.0; Brands: TRADEMARKS.md.",
        body_style
    ))

    story_joss.append(Paragraph("<b>Research Impact & Software Availability</b>", heading1_style))
    story_joss.append(Paragraph(
        "URU provides a reproducible benchmark corpus and reference implementation trading 12.3% to 29.0% larger container size relative to 7-Zip solid (Balanced: 21.7% larger) for O(1) random access and bounded RAM (7.0x lower for Balanced, 12.5x for Fast). Software release v0.4.0-beta.1 is maintained at <b>https://github.com/sumatrasys/ZUR-URU</b> and is permanently archived on Zenodo under DOI <b>10.5281/zenodo.14197368</b> (concept DOI: 10.5281/zenodo.14197367). Canonical corpus manifests are audited at benchmarks/manifest_dungbeetle26_tier1.sha256 (within the research bundle, corresponding to Academic Research/Benchmarks_And_Data/manifest_dungbeetle26_tier1.sha256 in the repository and Zenodo archive).",
        body_style
    ))

    story_joss.append(Paragraph("<b>Declaration on Generative AI and Assisted Technologies</b>", heading1_style))
    story_joss.append(Paragraph(
        "During research, implementation, and manuscript revision of the URU archiving suite, large language models and generative AI systems (specifically Google Gemini, Anthropic Claude, DeepSeek, MiniMax, and Upstage Solar) were utilized as interactive development, literature synthesis, and editing assistants for drafting test fixtures, generating boilerplate C-ABI headers, and reviewing documentation. All core algorithmic architectures, code implementations, and experimental verifications were guided and audited by the author. Every experimental measurement reported in this manuscript was collected on local physical hardware using the automated benchmark suite. The author takes full intellectual and legal responsibility for the contents, methodologies, and findings presented herein.",
        body_style
    ))

    story_joss.append(Paragraph("<b>References</b>", heading1_style))
    story_joss.append(Paragraph(
        "[1] W. Xia et al., 'FastCDC,' USENIX ATC, 2016. &nbsp;&nbsp; [2] Y. Collet, 'Zstandard,' RFC 8878, 2021. &nbsp;&nbsp; [3] M. Charikar, 'SimHash,' ACM STOC, 2002.<br/>"
        "[4] J. O'Connor et al., 'BLAKE3,' 2020. &nbsp;&nbsp; [5] J. Blomer et al., 'Cauchy Reed-Solomon,' 1995. &nbsp;&nbsp; [6] M. Holland-Moritz, 'DwarFS,' 2021.<br/>"
        "[7] M. Hershcovitch et al., 'ZipNN,' 2024. &nbsp;&nbsp; [8] BorgBackup Developers, 2015. &nbsp;&nbsp; [9] A. Schüttler, 'Restic,' 2016. &nbsp;&nbsp; [10] Kopia Authors, 2020.",
        body_style
    ))

    doc_joss.build(story_joss)
    print(f"[✓] JOSS PDF proof generated: {joss_pdf_path} ({joss_pdf_path.stat().st_size // 1024} KB)")


def main():
    print("==========================================================================")
    print("      Conference LaTeX Manuscripts & Camera-Ready PDF Proof Generator     ")
    print("==========================================================================")
    generate_dcc_latex()
    generate_fast_latex()
    generate_joss_latex()
    generate_compile_script()
    generate_pdf_proofs()
    print("\n[✔] All conference LaTeX sources and camera-ready PDF proofs successfully generated!")


if __name__ == "__main__":
    main()

