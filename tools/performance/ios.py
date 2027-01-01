"""Build, install, and run Release Metal performance baseline on a USB-connected iPhone."""
import argparse
import json
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile
import uuid

ROOT = Path(__file__).resolve().parents[2]
IOS_DIR = ROOT / 'apps' / 'mobile' / 'ios'
BUNDLE_ID = 'com.mise.app.yonjay'


def detect_physical_device():
    out = sp.check_output(['xcrun', 'devicectl', 'list', 'devices'], text=True)
    for line in out.splitlines():
        if 'physical' in line and ('available' in line or 'connected' in line):
            match = re.search(r'([0-9A-Fa-f]{8}-[0-9A-Fa-f]{16}|[0-9A-Fa-f-]{36})', line)
            if match:
                return match.group(1)
    raise RuntimeError('No available physical iOS device found via xcrun devicectl')


def detect_signing_team():
    profile_dir = Path.home() / 'Library' / 'Developer' / 'Xcode' / 'UserData' / 'Provisioning Profiles'
    if profile_dir.is_dir():
        for prof in profile_dir.glob('*.mobileprovision'):
            try:
                xml = sp.check_output(['security', 'cms', '-D', '-i', str(prof)], stderr=sp.DEVNULL, text=True)
            except sp.CalledProcessError:
                continue
            if BUNDLE_ID in xml:
                match = re.search(r'<key>TeamIdentifier</key>\s*<array>\s*<string>([A-Z0-9]{10})</string>', xml)
                if match:
                    return match.group(1)
    local_xcconfig = ROOT.parent / 'ironside' / 'platform-shells' / 'ios' / 'LocalSigning.xcconfig'
    if local_xcconfig.is_file():
        match = re.search(r'DEVELOPMENT_TEAM\s*=\s*([A-Z0-9]{10})', local_xcconfig.read_text(encoding='utf-8'))
        if match:
            return match.group(1)
    out = sp.check_output(['security', 'find-identity', '-v', '-p', 'codesigning'], text=True)
    match = re.search(r'Apple Development:.*\(([A-Z0-9]{10})\)', out)
    if match:
        return match.group(1)
    raise RuntimeError('No valid Apple Development team found')


def build_ios_release(team_id, skip_rust=False):
    if not skip_rust:
        sp.run(
            ['bash', str(IOS_DIR / 'build-ios.sh'), '--device', '--release'],
            cwd=ROOT,
            check=True,
            stdout=sys.stderr,
        )
    cmd = [
        'xcodebuild',
        '-project',
        str(IOS_DIR / 'MiseApp.xcodeproj'),
        '-target',
        'MiseApp',
        '-configuration',
        'Release',
        '-sdk',
        'iphoneos',
        f'DEVELOPMENT_TEAM={team_id}',
        'CODE_SIGN_STYLE=Automatic',
        'CODE_SIGN_ENTITLEMENTS=',
        '-allowProvisioningUpdates',
        'build',
    ]
    sp.run(cmd, cwd=ROOT, check=True, stdout=sys.stderr)
    app_path = IOS_DIR / 'build' / 'Release-iphoneos' / 'MiseApp.app'
    if not app_path.is_dir():
        raise FileNotFoundError(f'Release MiseApp.app not found at {app_path}')
    return app_path


def run_on_device(device_id, app_path, trials, remote_name):
    git_rev = sp.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    sp.run(
        ['xcrun', 'devicectl', 'device', 'install', 'app', '--device', device_id, str(app_path)],
        check=True,
        stdout=sys.stderr,
    )
    launch_cmd = [
        'xcrun',
        'devicectl',
        'device',
        'process',
        'launch',
        '--terminate-existing',
        '--console',
        '--device',
        device_id,
        BUNDLE_ID,
        '--',
        '--mise-perf-bench',
        '--trials',
        str(trials),
        '--out',
        remote_name,
        '--git',
        git_rev,
    ]
    sp.run(launch_cmd, check=True, stdout=sys.stderr)


def pull_trace(device_id, remote_name, local_dest):
    sp.run(
        [
            'xcrun',
            'devicectl',
            'device',
            'copy',
            'from',
            '--device',
            device_id,
            '--domain-type',
            'appDataContainer',
            '--domain-identifier',
            BUNDLE_ID,
            '--source',
            f'Documents/{remote_name}',
            '--destination',
            str(local_dest),
        ],
        check=True,
        stdout=sys.stderr,
    )


def main():
    parser = argparse.ArgumentParser(description='Run Mise Release performance baseline on physical iPhone.')
    parser.add_argument('trials', nargs='?', type=int, default=30, help='Trials per tier (default: 30)')
    parser.add_argument('--device', default=None, help='Physical iPhone UDID')
    parser.add_argument('--team', default=None, help='Apple Development Team ID')
    parser.add_argument('--built', action='store_true', help='Skip rebuilding Rust staticlib and Xcode app')
    parser.add_argument('--skip-rust', action='store_true', help='Skip rebuilding Rust staticlib only')
    parser.add_argument('--out-file', default=None, help='Optional output JSONL path (defaults to stdout)')
    args = parser.parse_args()

    device_id = args.device or detect_physical_device()
    team_id = args.team or detect_signing_team()
    print(f'[ios-perf] device={device_id} team={team_id} trials={args.trials}', file=sys.stderr)

    derived = IOS_DIR / 'build' / 'Release-iphoneos-derived'
    app_path = derived / 'Build' / 'Products' / 'Release-iphoneos' / 'MiseApp.app'
    if not args.built:
        app_path = build_ios_release(team_id, skip_rust=args.skip_rust)
    elif not app_path.is_dir():
        app_path = IOS_DIR / 'build' / 'Release-iphoneos' / 'MiseApp.app'

    remote_name = f'mise-perf-{uuid.uuid4()}.jsonl'
    run_on_device(device_id, app_path, args.trials, remote_name)

    with tempfile.TemporaryDirectory() as tmp:
        local_trace = Path(tmp) / remote_name
        pull_trace(device_id, remote_name, local_trace)
        content = local_trace.read_text(encoding='utf-8')
        # Sanity check first metadata line is valid JSON
        first_line = content.splitlines()[0]
        json.loads(first_line)
        if args.out_file:
            Path(args.out_file).write_text(content, encoding='utf-8')
        else:
            sys.stdout.write(content)
            sys.stdout.flush()


if __name__ == '__main__':
    main()
