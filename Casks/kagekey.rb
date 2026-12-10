cask "kagekey" do
  version "0.1.0"
  sha256 "75f0c5c8b64e95ea49906006fdcb654ff2daf7def8e8f34ddcf55764b3226211"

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
