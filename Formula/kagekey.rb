class Kagekey < Formula
  desc "Zero-bloat, predictive inline autosuggestions for Zsh"
  homepage "https://github.com/no-vici/kagekey"
  url "https://github.com/no-vici/kagekey/archive/refs/tags/v0.1.0.tar.gz"
  sha256 "94e940ba89262d2eccd425c8612462d31d42ad8b75888ed5310566c6c15a3ee8"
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
