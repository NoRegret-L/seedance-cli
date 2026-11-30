class SeedanceCli < Formula
  desc "Native MiMouse ModelHub Seedance video CLI"
  homepage "https://github.com/NoRegret-L/seedance-cli"
  version "0.2.5"
  depends_on :macos

  on_arm do
    url "https://github.com/NoRegret-L/seedance-cli/releases/download/v0.2.5/seedance-cli-v0.2.5-macos-arm64.tar.gz"
    sha256 "06ccc64a441abb873985809f2db5f58e56c615d8fea987b54fa4cb2ee46ac53a"
  end

  on_intel do
    url "https://github.com/NoRegret-L/seedance-cli/releases/download/v0.2.5/seedance-cli-v0.2.5-macos-x64.tar.gz"
    sha256 "d7b2dedbf7b2ea44f0947f51855150ea8d91a8f6b1c043bd7da9e780a2fc881c"
  end

  def install
    bin.install "seedance-cli"
  end

  test do
    assert_match "seedance-cli #{version}", shell_output("#{bin}/seedance-cli --version")
  end
end
