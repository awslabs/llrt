class Llrt < Formula
  desc "Lightweight JavaScript runtime"
  homepage "https://github.com/awslabs/llrt"
  version "0.10.0-beta"
  license "Apache-2.0"

  on_macos do
    on_arm do
      url "https://github.com/awslabs/llrt/releases/download/v0.10.0-beta/llrt-darwin-arm64.zip"
      sha256 "51dd5a05af665a010756f4bf0880436fc9e594425dee186559f4117af069897a"
    end
    on_intel do
      url "https://github.com/awslabs/llrt/releases/download/v0.10.0-beta/llrt-darwin-x64.zip"
      sha256 "85fcdfa578af34867b795bd161a24f857908566d3eec22f5868f0e471b5d989f"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/awslabs/llrt/releases/download/v0.10.0-beta/llrt-linux-arm64.zip"
      sha256 "c510e2366168288df1a9c91d44d50742228b905c4f98589082d96ce2913c83a7"
    end
    on_intel do
      url "https://github.com/awslabs/llrt/releases/download/v0.10.0-beta/llrt-linux-x64.zip"
      sha256 "0b4d15c05e43073b5884c3486705caa22a69276c09fb34e8475110dd8ee0c7d6"
    end
  end

  def install
    bin.install "llrt"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/llrt --version")
    assert_equal "hello", shell_output("#{bin}/llrt -e \"console.log('hello')\"").strip
  end
end
