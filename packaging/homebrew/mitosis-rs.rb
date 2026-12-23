class MitosisRs < Formula
  desc "Mitosis component compiler written in Rust"
  homepage "https://github.com/teamgroove/mitosis-rs"
  version "0.1.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/teamgroove/mitosis-rs/releases/download/v#{version}/mitosis-rs-v#{version}-aarch64-apple-darwin.tar.gz"
      sha256 "__SHA256_AARCH64_APPLE_DARWIN__"
    end

    on_intel do
      url "https://github.com/teamgroove/mitosis-rs/releases/download/v#{version}/mitosis-rs-v#{version}-x86_64-apple-darwin.tar.gz"
      sha256 "__SHA256_X86_64_APPLE_DARWIN__"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/teamgroove/mitosis-rs/releases/download/v#{version}/mitosis-rs-v#{version}-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "__SHA256_AARCH64_UNKNOWN_LINUX_GNU__"
    end

    on_intel do
      url "https://github.com/teamgroove/mitosis-rs/releases/download/v#{version}/mitosis-rs-v#{version}-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "__SHA256_X86_64_UNKNOWN_LINUX_GNU__"
    end
  end

  def install
    bin.install "mitosis-rs"
    bin.install "mitosis-rs-build"
  end

  test do
    assert_match "mitosis-rs", shell_output("#{bin}/mitosis-rs --help")
  end
end
