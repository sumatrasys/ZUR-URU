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
      sha256 "e8368ce996fd7bcbe6c1ad0f24c36cbb0b1a8f4a87c35bd83c600dfc35b5bdd9" # Updated on release
    else
      url "https://github.com/saleesh4u/URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-apple-darwin.tar.gz"
      sha256 "be43d87506ddfa00f32f2c1957c8362a884f896aa3bd6fcfeb28babd365b9b6d" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/saleesh4u/URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "5840582a983fcf8b3e0895263081e1fbe2e881de4405545d1ec20676be36d1c6"
    else
      url "https://github.com/saleesh4u/URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "d2ff679a93f49e61a9efe4ccbf7e5576ca5710f7572f165011a056bf3aabc6ce"
    end
  end

  def install
    bin.install "uru"
  end

  test do
    system "#{bin}/uru", "--help"
  end
end
