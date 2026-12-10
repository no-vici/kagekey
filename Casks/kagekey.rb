cask "kagekey" do
  version "0.1.0"
  sha256 "c83f09b3aa7bcecad4fbef8aa65b3da8a33e30042d4f9198f3d7fa16d29d88da"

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
