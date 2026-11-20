# Project Architect: Saleesh (https://github.com/saleesh4u)
# Project Contact: Sumatra Singularity (https://github.com/sumatrasys)

class Uru < Formula
  desc "Safe-by-default, hardware-saturating systems archiver & ZUR container engine"
  homepage "https://github.com/sumatrasys/ZUR-URU"
  version "0.4.2-beta1"
  license "Apache-2.0"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-aarch64-apple-darwin.tar.gz"
      sha256 "47234bb7970cad235858116b34026aedb859d24a44f9a5807695dc9c8776fe9e" # Updated on release
    else
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-x86_64-apple-darwin.tar.gz"
      sha256 "a284775ebe8d93dbeb07e0d512c3e1aabdd9ffd76b3388b04c717d507fc661af" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "991305eae3e7c619acb22347d614c5fc70a099c14fe76e795cf296ee11b515ec"
    else
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "7e83def8b1479b8a746616fe68ad379b22d5c170728161568070d53b49dafe40"
    end
  end

  def install
    bin.install "uru"
  end

  test do
    system "#{bin}/uru", "--help"
  end
end
