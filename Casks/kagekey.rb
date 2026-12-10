cask "kagekey" do
  version "0.1.0"
  sha256 "3ba2786624785bb6bdfbe15fc556579626ad060270680055243d217bc7526013"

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
