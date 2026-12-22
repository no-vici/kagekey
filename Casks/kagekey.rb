cask "kagekey" do
  version "0.1.2"
  sha256 "eb26d9e5c3b517ca398619908d5a4195a6e933c76e0ddef69a67688fd7ecacb2"

  url "https://github.com/no-vici/kagekey/releases/download/v#{version}/kagekey-#{version}-universal-apple-darwin.dmg"
  name "kagekey"
  desc "Zero-bloat, predictive inline autosuggestions for Zsh"
  homepage "https://github.com/no-vici/kagekey"

  binary "kagekey"

  caveats <<~EOS
    To enable kagekey in Zsh, import your history and add the init hook to ~/.zshrc:
      kagekey import
      echo 'eval "$(kagekey init zsh)"' >> ~/.zshrc
      exec zsh
  EOS
end
