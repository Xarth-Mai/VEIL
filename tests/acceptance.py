"""Create or check a candidate-specific register without running the executable."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
CASES = re.findall(r'^\| (T\d\d) \|', (ROOT / 'docs/DEVELOPMENT.md').read_text(encoding='utf-8'), re.M)


def candidate(binary, revision):
    data = binary.read_bytes()
    offset = int.from_bytes(data[60:64], 'little')
    if (data[:2] != b'MZ' or offset < 64
            or data[offset:offset+6] != b'PE\0\0\x64\x86'
            or data[offset+24:offset+26] != b'\x0b\x02'
            or data[offset+92:offset+94] != b'\x02\0'):
        raise ValueError('Expected an x64 PE32+ Windows GUI executable')
    return dict(revision=revision, sha256=hashlib.sha256(data).hexdigest(),
                architecture='x64', size_bytes=len(data))


# Each evidence reference covers all applicable devices of this category on the test host
OBSERVERS = ('ordinary', 'administrator', 'kernel')
CATEGORIES = ('internal_hardware', 'internal_storage', 'windows_installation',
              'ethernet_current', 'ethernet_permanent', 'wifi_current', 'wifi_permanent')


def template(identity):
    return dict(candidate=identity, windows_build=None, edition='', authorization='',
                exposure={category: {observer: dict(result='NotRun', evidence='')
                                     for observer in OBSERVERS} for category in CATEGORIES},
                gui=None,
                tests={key: dict(result='NotRun', reviewer='', evidence='') for key in CASES})


def object_only(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError('Duplicate register key ' + key)
        result[key] = value
    return result


def present(value):
    return isinstance(value, str) and bool(value.strip())


def exposure_errors(matrix):
    if not isinstance(matrix, dict) or set(matrix) != set(CATEGORIES):
        return ['T04 requires the complete exposure matrix']
    errors = []
    for category, observers in matrix.items():
        if not isinstance(observers, dict) or set(observers) != set(OBSERVERS):
            errors.append(f'T04 {category} requires all observer classes')
            continue
        excluded = [isinstance(row, dict) and row.get('result') == 'NotApplicable'
                    for row in observers.values()]
        if any(excluded) and not all(excluded):
            errors.append(f'T04 {category} applicability cannot depend on observer privileges')
        for observer, row in observers.items():
            if not isinstance(row, dict) or not present(row.get('evidence')):
                errors.append(f'T04 {category}/{observer} lacks redacted evidence')
                continue
            if row.get('result') == 'Pass':
                continue
            if (row.get('result') == 'NotApplicable' and present(row.get('reason'))
                    and category.startswith(('ethernet_', 'wifi_'))):
                continue
            errors.append(f'T04 {category}/{observer} has no verified outcome')
    return errors


def blockers(record, identity):
    if not isinstance(record, dict) or record.get('candidate') != identity:
        return ['Candidate mismatch']
    errors = []
    if identity['size_bytes'] > 3_000_000:
        errors.append('Executable exceeds 3 MB')
    build = record.get('windows_build')
    if type(build) is not int or build < 22631:
        errors.append('Missing or unsupported Windows build')
    for key in ('edition', 'authorization'):
        if not present(record.get(key)):
            errors.append('Missing ' + key)
    gui = record.get('gui')
    if (not isinstance(gui, dict) or gui.get('sha256') != identity['sha256']
            or type(gui.get('windows_build')) is not int or gui['windows_build'] != build):
        errors.append('Missing GUI measurements for this executable and Windows build')
    else:
        for mode, renderer in [('default', 'Hardware'), ('forced_warp', 'WARP')]:
            run = gui.get(mode)
            if not isinstance(run, dict) or run.get('renderer') != renderer:
                errors.append(f'{mode} requires {renderer} presentation evidence')
                continue
            paint = run.get('first_paint_ms')
            memory = run.get('idle_working_set_bytes')
            cpu = run.get('idle_cpu_ms_over_3s')
            if (type(paint) not in (int, float) or not 0 < paint < float('inf')
                    or mode == 'default' and paint > 300):
                errors.append(f'{mode} missing or out-of-budget first paint')
            if type(memory) is not int or memory <= 0 or mode == 'default' and memory > 20_000_000:
                errors.append(f'{mode} missing or out-of-budget working set')
            if type(cpu) not in (int, float) or not 0 <= cpu < float('inf'):
                errors.append(f'{mode} requires an idle CPU measurement')
    errors.extend(exposure_errors(record.get('exposure')))
    tests = record.get('tests')
    expected = [f'T{i:02}' for i in range(1, 15)]
    if not isinstance(tests, dict) or set(tests) != set(expected) or CASES != expected:
        errors.append('Expected exactly T01 through T14')
    else:
        for key, row in tests.items():
            if (not isinstance(row, dict) or row.get('result') != 'Pass'
                    or not present(row.get('reviewer')) or not present(row.get('evidence'))):
                errors.append(key + ' requires Pass, reviewer and evidence reference')
    return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=['init', 'check'])
    parser.add_argument('exe', type=Path)
    parser.add_argument('register', type=Path)
    args = parser.parse_args()
    revision = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    identity = candidate(args.exe, revision)
    if args.mode == 'init':
        with args.register.open('x', encoding='utf-8') as out:
            json.dump(template(identity), out, indent=2)
            out.write('\n')
        print('Created unverified register', args.register)
        return 0
    record = json.loads(args.register.read_text(encoding='utf-8-sig'), object_pairs_hook=object_only)
    errors = blockers(record, identity)
    if errors:
        print('Blocked', *errors, sep='\n', file=sys.stderr)
        return 1
    print('Register complete. Review the referenced evidence and publisher trust separately.')
    return 0


if __name__ == '__main__':
    try:
        sys.exit(main())
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
