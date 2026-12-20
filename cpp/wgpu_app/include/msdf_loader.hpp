#pragma once

#include <filesystem>
#include <unordered_map>

struct MsdfFont {
    struct Glyph {
        int x, y;
        int width, height;
        int xOffset, yOffset;
        int advance;
    };

    std::filesystem::path texturePath;
    std::unordered_map<char32_t, Glyph> glyphs;
    float sdfScale;
};

MsdfFont loadMsdfFont(std::filesystem::path const & path);
