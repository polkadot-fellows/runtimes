#!/usr/bin/env python3

import os
import sys
import json
import argparse
import subprocess
import tempfile
import _help

_HelpAction = _help._HelpAction

f = open('.github/workflows/runtimes-matrix.json', 'r')
runtimesMatrix = json.load(f)

runtimeNames = list(map(lambda x: x['name'], runtimesMatrix))

common_args = {
    '--continue-on-fail': {"action": "store_true", "help": "Won't exit(1) on failed command and continue with next "
                                                           "steps. Helpful when you want to push at least successful "
                                                           "pallets, and then run failed ones separately"},
    '--quiet': {"action": "store_true", "help": "Won't print start/end/failed messages in Pull Request"},
    '--clean': {"action": "store_true", "help": "Clean up the previous bot's & author's comments in Pull Request "
                                                "which triggered /cmd"},
}

parser = argparse.ArgumentParser(prog="/cmd ", description='A command runner for polkadot runtimes repo', add_help=False)
parser.add_argument('--help', action=_HelpAction, help='help for help if you need some help')  # help for help

subparsers = parser.add_subparsers(help='a command to run', dest='command')

"""
BENCH 
"""

bench_example = '''**Examples**:

 > runs all benchmarks
 
 %(prog)s
 
 > runs benchmarks for pallet_balances and pallet_multisig for all runtimes which have these pallets
 > --quiet makes it to output nothing to PR but reactions
 
 %(prog)s --pallet pallet_balances pallet_xcm_benchmarks::generic --quiet
 
 > runs bench for all pallets for polkadot runtime and continues even if some benchmarks fail
 
 %(prog)s --runtime polkadot --continue-on-fail 
 
 > does not output anything and cleans up the previous bot's & author command triggering comments in PR 
 
 %(prog)s --runtime polkadot kusama --pallet pallet_balances pallet_multisig --quiet --clean 

 '''

parser_bench = subparsers.add_parser('bench', help='Runs benchmarks', epilog=bench_example, formatter_class=argparse.RawDescriptionHelpFormatter)

for arg, config in common_args.items():
    parser_bench.add_argument(arg, **config)

parser_bench.add_argument('--runtime', help='Runtime(s) space separated', choices=runtimeNames, nargs='*', default=runtimeNames)
parser_bench.add_argument('--pallet', help='Pallet(s) space separated', nargs='*', default=[])

"""
FMT 
"""
parser_fmt = subparsers.add_parser('fmt', help='Formats code (cargo +nightly-VERSION fmt), fixes crate features (zepter) and formats configs (taplo format)')
for arg, config in common_args.items():
    parser_fmt.add_argument(arg, **config)

args, unknown = parser.parse_known_args()

print(f'args: {args}')

if args.command == 'bench':
    tempdir = tempfile.TemporaryDirectory()
    print(f'Created temp dir: {tempdir.name}')
    runtime_pallets_map = {}
    # runtime name -> pallet -> its benchmarked extrinsics
    runtime_extrinsics_map = {}
    failed_benchmarks = {}
    successful_benchmarks = {}

    profile = "production"

    print(f'Provided runtimes: {args.runtime}')
    # convert to mapped dict
    runtimesMatrix = list(filter(lambda x: x['name'] in args.runtime, runtimesMatrix))
    runtimesMatrix = {x['name']: x for x in runtimesMatrix}
    print(f'Filtered out runtimes: {runtimesMatrix}')

    # loop over remaining runtimes to collect available pallets
    for runtime in runtimesMatrix.values():
        print(f'-- compiling the runtime {runtime["name"]}')
        features = "runtime-benchmarks"
        features_extra = runtime.get("build_extra_features")
        if features_extra:
            features += "," + features_extra
        print(f'-- with features {features}')
        result = subprocess.run(
            ["cargo", "build", "-p", runtime['package'], "--profile", profile, "-q", "--features", features])
        if result.returncode != 0:
            print(f"Failed to build {runtime['name']}")
            sys.exit(1)
        print(f'-- listing pallets for benchmark for {runtime["name"]}')
        wasm_file = f"target/{profile}/wbuild/{runtime['package']}/{runtime['package'].replace('-', '_')}.wasm"
        result = subprocess.run(
            ["frame-omni-bencher", "v1", "benchmark", "pallet", "--no-csv-header", "--all", "--list", f"--runtime={wasm_file}"],
            capture_output=True, text=True)
        if result.returncode != 0:
            print(f"Failed to list pallets for {runtime['name']}: {result.stderr}")
            sys.exit(1)
        raw_pallets = result.stdout.split('\n')

        all_pallets = set()
        pallet_extrinsics = {}
        for pallet in raw_pallets:
            if pallet:
                columns = [column.strip() for column in pallet.split(',')]
                all_pallets.add(columns[0])
                if len(columns) > 1:
                    pallet_extrinsics.setdefault(columns[0], []).append(columns[1])
        runtime_extrinsics_map[runtime['name']] = pallet_extrinsics

        pallets = list(all_pallets)
        print(f'Pallets in {runtime}: {pallets}')
        runtime_pallets_map[runtime['name']] = pallets

    # filter out only the specified pallets from collected runtimes/pallets
    if args.pallet:
        print(f'Pallet: {args.pallet}')
        new_pallets_map = {}
        # keep only specified pallets if they exist in the runtime
        for runtime in runtime_pallets_map:
            if set(args.pallet).issubset(set(runtime_pallets_map[runtime])):
                new_pallets_map[runtime] = args.pallet

        runtime_pallets_map = new_pallets_map

    print(f'Filtered out runtimes & pallets: {runtime_pallets_map}')

    if not runtime_pallets_map:
        if args.pallet and not args.runtime:
            print(f"No pallets [{args.pallet}] found in any runtime")
        elif args.runtime and not args.pallet:
            print(f"{args.runtime} runtime does not have any pallets")
        elif args.runtime and args.pallet:
            print(f"No pallets [{args.pallet}] found in {args.runtime}")
        else:
            print('No runtimes found')
        sys.exit(0)

    header_path = os.path.abspath('./.github/scripts/cmd/file_header.txt')

    for runtime in runtime_pallets_map:
        for pallet in runtime_pallets_map[runtime]:
            config = runtimesMatrix[runtime]
            print(f'-- config: {config}')
            excluded_pallets = config.get("benchmarks_exclude_pallets", []) or []
            if pallet in excluded_pallets:
                print(f'-- skipping excluded pallet {pallet} in {runtime}')
                continue
            default_path = f"./{config['path']}/src/weights"
            xcm_path = f"./{config['path']}/src/weights/xcm"
            output_path = default_path if not pallet.startswith("pallet_xcm_benchmarks") else xcm_path
            templates = config.get("benchmarks_templates", {}) or {}
            template = templates.get(pallet)
            excluded_extrinsics = config.get("benchmarks_exclude_extrinsics", {}) or {}
            excluded = excluded_extrinsics.get(pallet, [])
            excluded_string = ",".join(f"{pallet}::{e}" for e in excluded)
            extrinsics = "*"
            if excluded and "::" in pallet:
                # `--exclude-extrinsics` takes `pallet::extrinsic` and cannot name a pallet that
                # has `::` in its own name, so select the remaining extrinsics instead.
                extrinsics = ",".join(
                    e for e in runtime_extrinsics_map[runtime].get(pallet, []) if e not in excluded)
                excluded_string = ""
                if not extrinsics:
                    # An empty `--extrinsic` selects everything, the excluded ones included.
                    print(f'-- skipping {pallet} in {runtime}: every extrinsic is excluded')
                    continue

            print(f'-- benchmarking {pallet} ({extrinsics}) in {runtime} into {output_path} using template {template} and excluded {excluded_string}')

            status = os.system(f"RUNTIME_LOG=off frame-omni-bencher v1 benchmark pallet "
                               f"--extrinsic={extrinsics} "
                               f"--runtime=target/{profile}/wbuild/{config['package']}/{config['package'].replace('-', '_')}.wasm "
                               f"--pallet={pallet} "
                               f"--header={header_path} "
                               f"--output={output_path} "
                               f"--wasm-execution=compiled  "
                               f"--steps=50 "
                               f"--repeat=20 "
                               f"--heap-pages=4096 "
                               f"--min-duration 1 "
                               f"--quiet "
                               f"{f'--template={template} ' if template else ''}"
                               f"{f'--exclude-extrinsics={excluded_string} ' if excluded_string else ''}"
                               )
            if status != 0 and not args.continue_on_fail:
                print(f'Failed to benchmark {pallet} in {runtime}')
                sys.exit(1)

            # Otherwise collect failed benchmarks and print them at the end
            # push failed pallets to failed_benchmarks
            if status != 0:
                failed_benchmarks[f'{runtime}'] = failed_benchmarks.get(f'{runtime}', []) + [pallet]
            else:
                successful_benchmarks[f'{runtime}'] = successful_benchmarks.get(f'{runtime}', []) + [pallet]

    if failed_benchmarks:
        print('❌ Failed benchmarks of runtimes/pallets:')
        for runtime, pallets in failed_benchmarks.items():
            print(f'-- {runtime}: {pallets}')

    if successful_benchmarks:
        print('✅ Successful benchmarks of runtimes/pallets:')
        for runtime, pallets in successful_benchmarks.items():
            print(f'-- {runtime}: {pallets}')

    tempdir.cleanup()

elif args.command == 'fmt':
    nightly_version = os.getenv('RUST_NIGHTLY_VERSION')
    command = f"cargo +nightly-{nightly_version} fmt"
    print(f'Formatting with `{command}`')
    nightly_status = os.system(f'{command}')

    # Fix feature propagation in `Cargo.toml` files, see `.config/zepter.yaml`.
    # `zepter` runs with `--offline`, so the dependencies have to be fetched first.
    zepter_status = os.system(f'cargo +nightly-{nightly_version} metadata --format-version=1 --locked > /dev/null')
    if zepter_status == 0:
        command = "zepter run default"
        print(f'Fixing features with `{command}`')
        zepter_status = os.system(command)
    if zepter_status != 0:
        print('❌ Zepter failed to fix features, run `zepter` locally to see the issues')

    # Runs after `zepter`, so its `Cargo.toml` changes are formatted too.
    command = "taplo format --config .config/taplo.toml"
    print(f'Formatting toml files with `{command}`')
    taplo_status = os.system(command)

    if nightly_status != 0 or zepter_status != 0 or taplo_status != 0:
        print('❌ Failed to format code')
        if not args.continue_on_fail:
            sys.exit(1)
