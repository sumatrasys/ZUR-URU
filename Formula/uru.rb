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
      sha256 "66559d0ec4f32dfb54173db758f0db85fcba925b35a464bdc1cbad7d125520e8" # Updated on release
    else
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-x86_64-apple-darwin.tar.gz"
      sha256 "6b5523d32e9c72e4324fd35428e3d80008044f77223cbfcbd4533ce0926585ff" # Updated on release
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "4ed8e9e03519e2b64f09d3b70657f596c6f5c3c22f4571cf6bfbe3fd85bdcbae"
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
