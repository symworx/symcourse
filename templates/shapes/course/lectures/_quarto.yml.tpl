# Quarto project for lecture slides (one index.md per module).
# Render locally; output is gitignored (`lectures/_built/`).
#
#   cd lectures && quarto render
#
# Add module-NN/index.md files to `render:` as you write them.
# Leave session.md and notes.md off that list.
project:
  type: default
  output-dir: _built
  render: []

format:
  html:
    toc: true
    toc-depth: 3
    theme: cosmo
    embed-resources: true
  revealjs:
    slide-level: 2
    slide-number: true
    embed-resources: true
    preview-links: true
