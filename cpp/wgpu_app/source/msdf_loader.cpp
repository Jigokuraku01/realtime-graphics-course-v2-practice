#include <msdf_loader.hpp>

#include <rapidjson/document.h>
#include <rapidjson/error/en.h>
#include <rapidjson/istreamwrapper.h>

#include <fstream>
#include <stdexcept>
#include <string>

MsdfFont loadMsdfFont(std::filesystem::path const & path) {
    std::ifstream input(path, std::ios::binary);
    if (!input) {
        throw std::runtime_error("failed to open MSDF font: " + path.string());
    }

    rapidjson::IStreamWrapper stream(input);
    rapidjson::Document document;
    document.ParseStream(stream);
    if (document.HasParseError()) {
        throw std::runtime_error("failed to parse MSDF font " + path.string() + " at byte "
            + std::to_string(document.GetErrorOffset()) + ": "
            + rapidjson::GetParseError_En(document.GetParseError()));
    }

    auto const pages = document["pages"].GetArray();
    if (pages.Size() != 1) {
        throw std::runtime_error("the MSDF loader expects exactly one atlas page");
    }

    MsdfFont font;
    font.texturePath = path.parent_path() / pages[0].GetString();
    font.sdfScale = document["distanceField"]["distanceRange"].GetFloat();
    for (auto const & glyph : document["chars"].GetArray()) {
        font.glyphs[glyph["id"].GetUint()] = {
            .x = glyph["x"].GetInt(),
            .y = glyph["y"].GetInt(),
            .width = glyph["width"].GetInt(),
            .height = glyph["height"].GetInt(),
            .xOffset = glyph["xoffset"].GetInt(),
            .yOffset = glyph["yoffset"].GetInt(),
            .advance = glyph["xadvance"].GetInt(),
        };
    }
    return font;
}
