"""Download a versioned GtoPdb source file for local use with your own API key."""

import argparse
import getpass
import re
import warnings
from pathlib import Path
from tempfile import NamedTemporaryFile
from urllib.error import HTTPError, URLError
from urllib.parse import urlencode
from urllib.request import HTTPRedirectHandler, Request, build_opener


class NoRedirects(HTTPRedirectHandler):
    def redirect_request(self, request, fp, code, msg, headers, newurl):
        # Never forward the API key to a redirect destination.
        return None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("release", help="Release shown next to your file on the provider's downloads page")
    parser.add_argument("filename", help="Value of the file parameter from the provider's download link")
    args = parser.parse_args()
    if not re.fullmatch(r"\d{4}\.\d+", args.release):
        parser.error("Release must look like YYYY.N.")
    if (
        not re.fullmatch(r"[a-zA-Z0-9_-][a-zA-Z0-9_.-]{0,127}", args.filename)
        or args.filename.endswith(".")
        or re.fullmatch(r"CON|PRN|AUX|NUL|COM[0-9]|LPT[0-9]", args.filename.split(".")[0], re.I)
    ):
        parser.error("Provide only the filename from the official download link.")

    path = Path(__file__).resolve().parents[1] / "data" / "cache" / "iuphar" / args.release / args.filename
    if path.exists():
        raise SystemExit(f"A local file already exists at {path}.")
    try:
        with warnings.catch_warnings():
            warnings.simplefilter("error", getpass.GetPassWarning)
            key = getpass.getpass("GtoPdb API key: ").strip()
    except (getpass.GetPassWarning, EOFError):
        raise SystemExit("Open an interactive terminal with hidden input to enter the key.") from None
    if not key or any(not 33 <= ord(char) <= 126 for char in key):
        raise SystemExit("Enter a valid GtoPdb API key.")

    url = "https://www.guidetopharmacology.org/gtopdb-downloads?" + urlencode({"file": args.filename})
    request = Request(url, headers={"GTP-API-Key": key})
    staging = None
    try:
        with build_opener(NoRedirects()).open(request, timeout=30) as response:
            if response.status != 200 or response.headers.get_content_type() in {"text/html", "application/xhtml+xml"}:
                raise SystemExit("GtoPdb did not return a download. Check your access and filename.")
            path.parent.mkdir(parents=True, exist_ok=True)
            with NamedTemporaryFile(dir=path.parent, delete=False) as output:
                staging = Path(output.name)
                size = 0
                while chunk := response.read(1024 * 1024):
                    size += len(chunk)
                    if size > 256 * 1024 * 1024:
                        raise SystemExit("Download exceeds the 256 MiB limit.")
                    output.write(chunk)
                if not size:
                    raise SystemExit("GtoPdb returned an empty file.")
        staging.rename(path)
    except HTTPError as error:
        raise SystemExit(f"GtoPdb returned HTTP {error.code}. Check your access and filename.") from None
    except (URLError, TimeoutError):
        raise SystemExit("Could not reach the official GtoPdb download service.") from None
    finally:
        if staging is not None:
            staging.unlink(missing_ok=True)
    print(f"Saved to {path}")


if __name__ == "__main__":
    main()
