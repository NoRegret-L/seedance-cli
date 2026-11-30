class SeedanceCli < Formula
  desc "Native MiMouse ModelHub Seedance video CLI"
  homepage "https://github.com/NoRegret-L/seedance-cli"
  version "0.2.3"
  depends_on :macos

  on_arm do
    url "https://github.com/NoRegret-L/seedance-cli/releases/download/v0.2.3/seedance-cli-v0.2.3-macos-arm64.tar.gz"
    sha256 "1ab0fba8e8efe5ec6a79e489527f0b2d7f2d1aaa01d51bd2879471ab70e08e46"
  end

  on_intel do
    url "https://github.com/NoRegret-L/seedance-cli/releases/download/v0.2.3/seedance-cli-v0.2.3-macos-x64.tar.gz"
    sha256 "b0beabd05010965d553fbee96abbbb65875aa59d227092541f09ebb62bafa4e4"
  end

  def install
    bin.install "seedance-cli"
  end

  test do
    assert_match "seedance-cli #{version}", shell_output("#{bin}/seedance-cli --version")
  end
end
