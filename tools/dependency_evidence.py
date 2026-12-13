#!/usr/bin/env python3
import argparse
import hashlib
import json
from pathlib import Path
import sys


def canonical_json(value):
    return (json.dumps(value, indent=2, sort_keys=True, ensure_ascii=False) + '\n').encode('utf-8')


def load_graph(path):
    try:
        payload = json.loads(path.read_text(encoding='utf-8'))
    except (OSError, UnicodeError, json.JSONDecodeError) as error:
        raise ValueError(f'invalid graph JSON: {error}') from error
    nodes = payload.get('graph', {}).get('nodes')
    if not isinstance(nodes, dict) or not nodes:
        raise ValueError('invalid graph JSON: graph.nodes must be a non-empty object')
    return payload, nodes


def node_record(key, node):
    name = node.get('name')
    version = node.get('version')
    if not isinstance(name, str) or not name or not isinstance(version, str) or not version:
        raise ValueError(f'invalid graph node {key}: name and version are required')
    license_id = node.get('license')
    if not license_id and name == 'cipher-trader':
        license_id = 'MIT'
    if not isinstance(license_id, str) or not license_id:
        raise ValueError(f'node {name}/{version} has missing license metadata')
    return {
        'id': str(key),
        'name': name,
        'version': version,
        'package_id': node.get('package_id', ''),
        'license': license_id,
        'sha256': node.get('sha256', ''),
        'dependencies': sorted(str(item) for item in node.get('dependencies', {})),
    }


def build_evidence(payload, nodes, compiler, graph_sha256):
    records = [node_record(key, nodes[key]) for key in sorted(nodes, key=lambda item: (len(str(item)), str(item)))]
    by_id = {record['id']: record for record in records}
    edges = {}
    for key in sorted(nodes, key=lambda item: (len(str(item)), str(item))):
        dependencies = nodes[key].get('dependencies', {})
        if not isinstance(dependencies, dict):
            raise ValueError(f'invalid dependencies for graph node {key}')
        edges[str(key)] = sorted(str(dependency) for dependency in dependencies)
    for dependencies in edges.values():
        for dependency in dependencies:
            if dependency not in by_id:
                raise ValueError(f'graph references unknown node {dependency}')

    graph_document = {'compiler': compiler, 'nodes': records, 'edges': edges}
    components = []
    for record in records:
        components.append({
            'type': 'library',
            'bom-ref': f"{record['name']}@{record['version']}",
            'name': record['name'],
            'version': record['version'],
            'purl': f"pkg:conan/{record['name']}@{record['version']}",
            'licenses': [{'license': {'id': record['license']}}],
        })
    graph_hash = hashlib.sha256(canonical_json(graph_document)).hexdigest()
    sbom = {
        '$schema': 'http://cyclonedx.org/schema/bom-1.6.schema.json',
        'bomFormat': 'CycloneDX',
        'specVersion': '1.6',
        'serialNumber': f'urn:uuid:{graph_hash[:32]}',
        'version': 1,
        'metadata': {'component': {'type': 'application', 'name': 'cipher-trader', 'version': '0.1.0'}},
        'components': components,
        'dependencies': [
            {'ref': f"{by_id[key]['name']}@{by_id[key]['version']}",
             'dependsOn': [f"{by_id[dep]['name']}@{by_id[dep]['version']}" for dep in edges[key]]}
            for key in sorted(edges, key=lambda item: (len(item), item))
        ],
    }
    licenses = {
        'dependencies': [
            {'name': record['name'], 'version': record['version'], 'license': record['license']}
            for record in records
        ],
    }
    provenance = {
        'compiler': compiler,
        'graph_sha256': graph_sha256,
        'node_count': len(records),
        'generator': 'tools/dependency_evidence.py/1',
    }
    return {
        'dependency-graph.json': graph_document,
        'sbom.cyclonedx.json': sbom,
        'licenses.json': licenses,
        'provenance.json': provenance,
    }


def main():
    parser = argparse.ArgumentParser(description='Generate deterministic dependency evidence from a Conan graph.')
    parser.add_argument('--graph', type=Path, required=True)
    parser.add_argument('--compiler', required=True)
    parser.add_argument('--output-dir', type=Path, required=True)
    args = parser.parse_args()
    try:
        payload, nodes = load_graph(args.graph)
        documents = build_evidence(
            payload, nodes, args.compiler, hashlib.sha256(args.graph.read_bytes()).hexdigest())
        args.output_dir.mkdir(parents=True, exist_ok=True)
        for name, document in documents.items():
            (args.output_dir / name).write_bytes(canonical_json(document))
    except (OSError, ValueError) as error:
        print(error, file=sys.stderr)
        return 2
    print(f'wrote {len(documents)} dependency evidence artifacts to {args.output_dir}')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
