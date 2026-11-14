# Project Architect: Saleesh (https://github.com/saleesh4u)
# Project Contact: Sumatra Singularity (https://github.com/sumatrasys)

class Uru < Formula
  desc "Safe-by-default, hardware-saturating systems archiver & ZUR container engine"
  homepage "https://github.com/sumatrasys/ZUR-URU"
  version "0.4.0-beta.1"
  license "Apache-2.0"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-apple-darwin.tar.gz"
      sha256 "aae2dd9becfb7a88cd221c3c11a451b919c74a110d5c5f601359000f7a206140" # Updated on release
    else
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-apple-darwin.tar.gz"
      sha256 "34dc68e33f2cc57f0894976150dc288d525338f404f97aa48a9facb6522aaf4c" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "34a5c1cccd1e20a01f83be09f5a141a70466bf584b479ea180c5d6c672e6d66a"
    else
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "5c4d4f6627ec18d68457edd40cd44627181286dc05fd07e6de1d31d28fbe64af"
    end
  end

  def install
    bin.install "uru"
  end

  test do
    system "#{bin}/uru", "--help"
  end
end
