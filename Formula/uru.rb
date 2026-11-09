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
      sha256 "2e738746537b51e1945d030fcd98189d365faf0339dbb1255633c7b0d315758a" # Updated on release
    else
      url "https://github.com/saleesh4u/zur-uru/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-apple-darwin.tar.gz"
      sha256 "3dfa89d56c9d1c70d4b0af85eab37a5dacf4cc87e7e14484543dd452ebbc94e9" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/saleesh4u/zur-uru/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "94f0bafde48afbc1ec3df27bd9c8b266e04dd3973d0e051c5dbbf19c99088476"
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
