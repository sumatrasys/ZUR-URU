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
      sha256 "d661d571a649f76cb32a33ab6029a4894d9e435d5638866510292c674bb0e0f2" # Updated on release
    else
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-apple-darwin.tar.gz"
      sha256 "720d506ae8e96d29ec00911e74e727630587e45410d933c0cc5acfd0a665e886" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "4a1589ea6ba1516c23cc5ee61dc22560896c215a32b30f833f4883c9e67d07d0"
    else
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "b63bfb9020770df4ca674daf16c84f9c9569a4be1de4684973bf9a5433aba076"
    end
  end

  def install
    bin.install "uru"
  end

  test do
    system "#{bin}/uru", "--help"
  end
end
