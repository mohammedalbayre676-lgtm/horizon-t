# Third-party source adaptations

Dependency licenses remain applicable independently of this list. This file records direct source adaptations added to this checkout.

## Terraria-Plr-Editor v315 prefix layout

- Project: https://github.com/royalrizen/Terraria-Plr-Editor
- Revision: `0c514f6e2225c961155b9350068c2b20ef8ac833`.
- Source: `src/terraria_player/parser/player.py`; v283+ team byte after hair dye and the tax-money field interpretation.
- Adaptation: version-specific parsing in `crates/player/src/retail_preview.rs`. Only v279/v315 prefixes are accepted; the editor, item database, write operations and broad version acceptance are not adopted.

MIT License

Copyright (c) 2026 Rizen

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

## TerraFirma base terrain framing

- Project: https://github.com/mrkite/TerraFirma
- Revision: `d573458d59302f7cbd6153f042e2f7ca723b0173`.
- Source: `src/uvrules.cpp`, `uvRules` base table and connectivity bit layout.
- Adaptation: `crates/world/src/tile_framing.rs`. The existing deterministic variant selection is retained. Specialized grass, blending, cactus, large-tile and wall rules are not imported.

Copyright (c) 2015, seancode
Copyright 2025 Sean Kasun
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.
* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF
THE POSSIBILITY OF SUCH DAMAGE.

## Gopheria player-prefix reader

- Project: https://gitlab.com/nicolaw/gopheria
- Source inspected: `player/player.go`, retrieved 2026-11-18 from `main`.
- Retrieved source SHA-256: `316D6C4F81F934E63D6D694D18D5206ED71A1C3C96A6207DDF3CBE891E324AB6`.
- Adaptation: the v279 header, appearance, fixed equipment and inventory field order in `crates/player/src/retail_preview.rs`. Bounds checks, strict version acceptance, errors, preview-only behavior and tests are implemented locally. Later sections and Gopheria's heuristic loadout search are not adopted.
- This does not grant rights to Terraria code or assets and does not certify retail compatibility. Synthetic tests are not genuine retail save fixtures.

MIT License

Copyright (c) 2026 Nicola Worthington

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
