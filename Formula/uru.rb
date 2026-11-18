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
      sha256 "70c1e240be53a98ec507401a9fc860bea0da80a4814865583188f120d46f949e" # Updated on release
    else
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-apple-darwin.tar.gz"
      sha256 "4166fbf80aa409e20bd22cb51f2fe9c34e3756ae12e29ae96050eac1a364af2c" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "643c5585ea9d9528cc9af51ae10aae31fa9e1d23758de2774340303acbf446c5"
    else
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "3f813348337864354552c3517dacef4f4838c5b54ff30ea038f30cdb3156a1a5"
    end
  end

  def install
    bin.install "uru"
  end

  test do
    system "#{bin}/uru", "--help"
  end
end
