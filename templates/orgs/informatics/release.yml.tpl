name: Release

on:
  pull_request:
    types: [closed]
    branches: [main]
  push:
    tags:
      - "v*.*.*"

permissions:
  contents: write

jobs:
  release:
    uses: __GITHUB_ORG__/.github/.github/workflows/create-release.yml@main
    secrets: inherit
