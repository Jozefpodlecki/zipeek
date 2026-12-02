import argparse
import hashlib
import json
import urllib.parse
import urllib.request
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
DESTINATION = ROOT / "crates/zipeek-app/src/downloads/catalog.json"
REVISIONS = {
    "madebyollin/sdxl-vae-fp16-fix": "207b116dae70ace3637169f1ddd2434b91b3a8cd",
    "openai/clip-vit-large-patch14": "32bd64288804d66eefd0ccbe215aa642df71cc41",
    "laion/CLIP-ViT-bigG-14-laion2B-39B-b160k": "743c27bd53dfe508a0ade0f50698f99b39d03bec",
    "HauhauCS/Qwen3.5-9B-Uncensored-HauhauCS-Aggressive": "0a41c68809d375475f954be12ba7c40efa56c2a9",
    "Qwen/Qwen3-ASR-0.6B": "5eb144179a02acc5e5ba31e748d22b0cf3e303b0",
    "Qwen/Qwen3-TTS-12Hz-0.6B-CustomVoice": "85e237c12c027371202489a0ec509ded67b5e4b5",
    "stabilityai/stable-diffusion-xl-base-1.0": "462165984030d82259a11f4367a4eed129e94a7b",
}


def fetch(url, limit=8 * 1024 * 1024):
    request = urllib.request.Request(url, headers={"User-Agent": "Zipeek-model-catalogue"})
    with urllib.request.urlopen(request, timeout=45) as response:
        data = response.read(limit + 1)
    if len(data) > limit:
        raise ValueError("Metadata exceeds permitted size")
    return data


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--refresh", action="store_true")
    args = parser.parse_args()
    metadata = {}

    def source(repo):
        if repo not in metadata:
            revision = "main" if args.refresh else REVISIONS.get(repo, "main")
            info = json.loads(fetch(f"https://huggingface.co/api/models/{repo}/revision/{revision}?blobs=true"))
            if info.get("gated") or info.get("private"):
                raise ValueError(f"Only public ungated model packs are supported: {repo}")
            metadata[repo] = info
        return metadata[repo]

    def files(repo, mappings):
        info = source(repo)
        siblings = {item["rfilename"]: item for item in info["siblings"]}
        result = []
        for remote, local in mappings:
            item = siblings[remote]
            url = f"https://huggingface.co/{repo}/resolve/{info['sha']}/{urllib.parse.quote(remote, safe='/')}"
            digest = item.get("lfs", {}).get("sha256")
            size = item.get("size")
            if digest is None:
                data = fetch(url)
                digest, size = hashlib.sha256(data).hexdigest(), len(data)
            if not size or len(digest) != 64:
                raise ValueError(f"Missing immutable file metadata: {repo}/{remote}")
            result.append({"url": url, "path": local, "size": size, "sha256": digest})
        return result

    def pack(identifier, name, slot, repo, entry, license_name, hardware, mappings):
        info = source(repo)
        return {
            "id": identifier, "revision": info["sha"], "name": name, "slot": slot,
            "source": f"https://huggingface.co/{repo}/tree/{info['sha']}",
            "license": license_name, "license_url": f"https://huggingface.co/{repo}/blob/{info['sha']}/README.md",
            "hardware": hardware, "entry": entry, "files": files(repo, mappings),
        }

    gguf = "Qwen3.5-9B-Uncensored-HauhauCS-Aggressive-Q4_K_M.gguf"
    ai = pack("qwen35-9b-q4", "Qwen3.5 9B Q4_K_M", "ai", "HauhauCS/Qwen3.5-9B-Uncensored-HauhauCS-Aggressive", gguf,
              "Apache 2.0", "Local text inference. Allow memory above the download size; usage depends on context length.",
              [(gguf, gguf), ("README.md", "README.md")])
    speech_files = ["model.safetensors", "config.json", "generation_config.json", "preprocessor_config.json", "vocab.json", "merges.txt", "tokenizer_config.json", "README.md"]
    stt = pack("qwen3-asr-06b", "Qwen3 ASR 0.6B", "stt", "Qwen/Qwen3-ASR-0.6B", "model.safetensors",
               "Apache 2.0", "Speech recognition and Live STT share this model. CPU is the current default.",
               [(name, name) for name in speech_files])
    tts_files = speech_files + [f"speech_tokenizer/{name}" for name in ["model.safetensors", "config.json", "configuration.json", "preprocessor_config.json"]]
    tts = pack("qwen3-tts-06b", "Qwen3 TTS CustomVoice 0.6B", "tts", "Qwen/Qwen3-TTS-12Hz-0.6B-CustomVoice", "model.safetensors",
               "Apache 2.0", "Speech synthesis uses CUDA by default; a CPU mode is available. Memory needs exceed the download size.",
               [(name, name) for name in tts_files])
    base = "stabilityai/stable-diffusion-xl-base-1.0"
    image = pack("sdxl-base-10", "SDXL Base 1.0", "image", base, ".", "OpenRAIL++ and MIT",
                 "Requires a supported NVIDIA CUDA GPU and enough memory for SDXL inference.",
                 [(name, f"base/{name}") for name in ["unet/diffusion_pytorch_model.fp16.safetensors", "text_encoder/model.fp16.safetensors", "text_encoder_2/model.fp16.safetensors"]] + [("LICENSE.md", "licenses/sdxl-LICENSE.md"), ("README.md", "licenses/sdxl-README.md")])
    for repo, mapping in [
        ("madebyollin/sdxl-vae-fp16-fix", [("diffusion_pytorch_model.safetensors", "vae/diffusion_pytorch_model.safetensors"), ("README.md", "licenses/vae-README.md")]),
        ("openai/clip-vit-large-patch14", [("tokenizer.json", "clip/tokenizer.json"), ("README.md", "licenses/clip-README.md")]),
        ("laion/CLIP-ViT-bigG-14-laion2B-39B-b160k", [("tokenizer.json", "clip2/tokenizer.json"), ("README.md", "licenses/clip2-README.md")]),
    ]:
        image["files"].extend(files(repo, mapping))
    image["revision"] = hashlib.sha256(json.dumps(image["files"], sort_keys=True).encode()).hexdigest()[:40]
    result = [ai, image, tts, stt]
    DESTINATION.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    for item in result:
        print(item["id"], len(item["files"]), "files", sum(f["size"] for f in item["files"]), "bytes")
    print("Pinned repositories:", json.dumps({repo: info["sha"] for repo, info in metadata.items()}, sort_keys=True))


if __name__ == "__main__":
    main()
