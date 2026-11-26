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
      sha256 "c2fbff146fcafa6fe4c8bd27531e6e40e2e5ecfe2b8c683f12e1151fb38b3fc9" # Updated on release
    else
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-x86_64-apple-darwin.tar.gz"
      sha256 "3bbc031dcfd75c8dcf63407aa989dbf5b62276c5d767ca8112dc2dac75a33ebd" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "62672fd669fb1ec9c2d0d23655f5fe4f23b3454f91086c456e66416d14e137fe"
    else
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "c949d946a51a9aaa8c593d274773ff2acb62ab3601d651f6d8ad4a0817a03d1a"
    end
  end

  def install
    bin.install "uru"
  end

  test do
    system "#{bin}/uru", "--help"
  end
end
