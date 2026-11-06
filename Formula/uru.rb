# Project Architect: Saleesh (https://github.com/saleesh4u)
# Contact: https://github.com/saleesh4u

class Uru < Formula
  desc "Safe-by-default, hardware-saturating systems archiver & ZUR container engine"
  homepage "https://github.com/saleesh4u/URU"
  version "0.4.0-beta.1"
  license "Apache-2.0"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/saleesh4u/URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000" # Updated on release
    else
      url "https://github.com/saleesh4u/URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/saleesh4u/URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    else
      url "https://github.com/saleesh4u/URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  def install
    bin.install "uru"
  end

  test do
    system "#{bin}/uru", "--help"
  end
end
