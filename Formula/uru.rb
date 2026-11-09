# Project Architect: Saleesh (https://github.com/saleesh4u)
# Contact: https://github.com/saleesh4u

class Uru < Formula
  desc "Safe-by-default, hardware-saturating systems archiver & ZUR container engine"
  homepage "https://github.com/saleesh4u/zur-uru"
  version "0.4.0-beta.1"
  license "Apache-2.0"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/saleesh4u/zur-uru/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-apple-darwin.tar.gz"
      sha256 "98bd54bd7d6beb9ea82f98b048d128a13551935c5a5db3592d3b4777d48673c7" # Updated on release
    else
      url "https://github.com/saleesh4u/zur-uru/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-apple-darwin.tar.gz"
      sha256 "bd50b727578898b477aec67870cfa8508ade9a47a68a7ed1e251af4d00c1a178" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/saleesh4u/zur-uru/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "8feff77487bc8b2045a5f8fbf376a79110b13249dcc60ab3a6ce451febd3dd0f"
    else
      url "https://github.com/saleesh4u/zur-uru/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-unknown-linux-musl.tar.gz"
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
