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
      sha256 "565f4b84d40dcb75f215905a1a762435207fad8869fc19d6037a3d761c23bd1f" # Updated on release
    else
      url "https://github.com/saleesh4u/URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-apple-darwin.tar.gz"
      sha256 "8e321d3b8155082c9d9417d9eaeb89e29666c1d7e1e19e6e9d88ff0a0f6f5dda" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/saleesh4u/URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "d6ee997ec5bf1c5852e12f8f2acec89db0b4b3a9495f65464b771a6093496821"
    else
      url "https://github.com/saleesh4u/URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "b7fc1e0cce120b55794e00ba7d3db0c94938f8e26b0e82fdd5d3b193395c126a"
    end
  end

  def install
    bin.install "uru"
  end

  test do
    system "#{bin}/uru", "--help"
  end
end
