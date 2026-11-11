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
      sha256 "3dc4a43f2aebdb3ba2402471b0e8416ebd8d794b342a0559d8df7593b76f4898" # Updated on release
    else
      url "https://github.com/saleesh4u/zur-uru/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-apple-darwin.tar.gz"
      sha256 "335be0707b006d253344d6aedfd8dd6e6e6589329f4a6cb9816e7ce6b7bbf02f" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/saleesh4u/zur-uru/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "50ad7439c39807d0660facf8cb62b48789927baa8c21673af87aab8f50da9a17"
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
