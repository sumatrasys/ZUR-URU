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
      sha256 "c8fb8a1cc62a7a92af99076ed34a6e00ae0e8797171db57f6b8d8cb6ba8a483d" # Updated on release
    else
      url "https://github.com/saleesh4u/URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-apple-darwin.tar.gz"
      sha256 "e0e37d7041cb7efacc3b71bc19d55a2dd9bfee8002d227d21a29e6a6579719b1" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/saleesh4u/URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "4be0e2418f4fd4872d57eb39934b1bef134200c6058c0c8175b42ca6c94aa381"
    else
      url "https://github.com/saleesh4u/URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "7f877aa7edd8bb7e34027e1a6d1f6591ac78b587ff3eeda6add258962e34598e"
    end
  end

  def install
    bin.install "uru"
  end

  test do
    system "#{bin}/uru", "--help"
  end
end
