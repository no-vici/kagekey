class Kagekey < Formula
  desc "Zero-bloat, predictive inline autosuggestions for Zsh"
  homepage "https://github.com/no-vici/kagekey"
  url "https://github.com/no-vici/kagekey/archive/refs/tags/v0.1.1.tar.gz"
  sha256 "a1e83ffcdcd6dd6971e5a7067c806d155fba448abe0caccbd5e52fa386d08015"
  license "GPL-3.0-only"
  head "https://github.com/no-vici/kagekey.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
  end

  def caveats
    <<~EOS
      To enable kagekey in Zsh, import your history and add the init hook to ~/.zshrc:
        kagekey import
        echo 'eval "$(kagekey init zsh)"' >> ~/.zshrc
        exec zsh
    EOS
  end

  test do
    assert_match "kagekey", shell_output("#{bin}/kagekey --help")
  end
end
