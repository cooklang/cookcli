# Recipe Command

Parse and display Cooklang recipe files.

## Usage

```
cook recipe [OPTIONS] [RECIPE]
```

## Arguments

| Argument | Description |
|----------|-------------|
| `[RECIPE]` | Recipe file to read (stdin if not specified). Supports full path, relative path, recipe name, or scaling syntax (`recipe.cook:2`). The `.cook` extension is optional. |

## Options

| Option | Description |
|--------|-------------|
| `-f, --format <FORMAT>` | Output format: `human` (default), `json`, `yaml`, `cooklang`, `markdown`, `latex`, `typst`, `schema` |
| `-s, --scale <SCALE>` | Scaling factor for ingredient quantities (default: 1) |
| `-o, --output <FILE>` | Output file (format inferred from extension) |
| `--pretty` | Pretty-print JSON and YAML output |
| `-p, --paper-size <SIZE>` | Paper size for `latex`/`typst` output: `a4` (default), `letter`, `a5`, `legal` |
| `-m, --margin <CM>` | Page margin in centimeters for `latex`/`typst` output, applied to all sides (default: 2.5) |
| `--lang <LANG>` | Language of the headings and labels in `human`, `markdown`, `latex` and `typst` output (see below) |

## Examples

```bash
# View a recipe
cook recipe "Neapolitan Pizza"

# Scale a recipe 2x
cook recipe "Pasta.cook:2"

# Export as JSON
cook recipe "Neapolitan Pizza" -f json --pretty

# Save as Markdown
cook recipe "Neapolitan Pizza" -f markdown -o pizza.md

# Export as LaTeX with US Letter paper and 3cm margins
cook recipe "Neapolitan Pizza" -f latex --paper-size letter --margin 3 -o pizza.tex

# Headings in German
cook recipe "Neapolitan Pizza" --lang de

# Read from stdin
cat recipe.cook | cook recipe

# View a menu file
cook recipe "2 Day Plan.menu"
```

## Notes

- The headings and labels (Ingredients, Steps, servings, ...) follow `--lang`, then the first of `LC_ALL`, `LC_MESSAGES` or `LANG` that is set, then the system locale, and fall back to en-US. Supported: en-US, de-DE, nl-NL, fr-FR, es-ES, eu-ES, sv-SE, it-IT, ja-JP, el-GR, zh-CN, cs-CZ, ar-SA, tr-TR; a bare code like `de` works too. The recipe text itself is not translated, and JSON, YAML, Cooklang and schema output stay the same in every language
- The `.cook` extension is optional and added automatically
- Scaling can use inline `:N` syntax or `--scale N` flag; inline takes precedence
- Menu files (`.menu`) are supported and scaling applies to all referenced recipes
- Output format is inferred from `-o` file extension when `-f` is not specified
