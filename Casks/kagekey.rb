cask "kagekey" do
  version "0.1.1"
  sha256 "7aecaeea5f31acec928bea0e52fe4c82a6a1f0cc1b6257df6c081234fad87698"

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
