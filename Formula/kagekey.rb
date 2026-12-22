class Kagekey < Formula
  desc "Zero-bloat, predictive inline autosuggestions for Zsh"
  homepage "https://github.com/no-vici/kagekey"
  url "https://github.com/no-vici/kagekey/archive/refs/tags/v0.1.2.tar.gz"
  sha256 "2693b22023e07acda008050070b5832e4dca371dfc760d63c9e8a4b8f26a02af"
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
