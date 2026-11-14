# Project Architect: Saleesh (https://github.com/saleesh4u)
# Contact: https://github.com/saleesh4u

class Uru < Formula
  desc "Safe-by-default, hardware-saturating systems archiver & ZUR container engine"
  homepage "https://github.com/sumatrasys/ZUR-URU"
  version "0.4.0-beta.1"
  license "Apache-2.0"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-apple-darwin.tar.gz"
      sha256 "8a55931a0aece081508a10b9962f672c2145ee8279d66761d2907fca8bc68133" # Updated on release
    else
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-apple-darwin.tar.gz"
      sha256 "70f1fa372da112a630c9a7c76776775ad561829f260873dc03d2c0ec49b8209a" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "dddcbf3cdc7fc5d1f6d4549b92ddab264d7aa495a15d1aea3a378722e9cd742b"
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
