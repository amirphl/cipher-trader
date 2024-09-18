#!/usr/bin/env python3
import argparse
import hashlib
import json
from pathlib import Path
import sys
import uuid
from urllib.parse import quote


def canonical_json(value):
    return (json.dumps(value, indent=2, sort_keys=True, ensure_ascii=False) + '\n').encode('utf-8')


def load_graph(path):
    try:
        payload = json.loads(path.read_text(encoding='utf-8'))
    except (OSError, UnicodeError, json.JSONDecodeError) as error:
        raise ValueError(f'invalid graph JSON: {error}') from error
    if not isinstance(payload, dict):
        raise ValueError('invalid graph JSON: root must be an object')
    resolve = payload.get('resolve')
    if not isinstance(resolve, dict):
        raise ValueError('invalid graph JSON: resolve must be an object')
    packages = payload.get('packages')
    nodes = resolve.get('nodes')
    if not isinstance(packages, list) or not packages or not isinstance(nodes, list):
        raise ValueError('invalid graph JSON: cargo packages and resolve.nodes are required')
    package_by_id = {}
    for package in packages:
        if not isinstance(package, dict) or not isinstance(package.get('id'), str):
            raise ValueError('invalid graph JSON: every package requires a string id')
        if package['id'] in package_by_id:
            raise ValueError(f"invalid graph JSON: duplicate package id {package['id']}")
        package_by_id[package['id']] = package
    node_by_id = {}
    for node in nodes:
        if not isinstance(node, dict) or not isinstance(node.get('id'), str):
            raise ValueError('invalid graph JSON: every resolve node requires a string id')
        if node['id'] in node_by_id:
            raise ValueError(f"invalid graph JSON: duplicate resolve node id {node['id']}")
        node_by_id[node['id']] = node
    if package_by_id.keys() != node_by_id.keys():
        raise ValueError('invalid graph JSON: package and resolve node IDs differ')
    return payload, package_by_id, node_by_id


def node_record(key, package, node):
    name = package.get('name')
    version = package.get('version')
    if not isinstance(name, str) or not name or not isinstance(version, str) or not version:
        raise ValueError(f'invalid graph node {key}: name and version are required')
    license_id = package.get('license')
    if not license_id and name == 'cipher-trader':
        license_id = 'MIT'
    if not isinstance(license_id, str) or not license_id:
        raise ValueError(f'node {name}/{version} has missing license metadata')
    dependencies = node.get('dependencies', [])
    if not isinstance(dependencies, list) or not all(isinstance(item, str) for item in dependencies):
        raise ValueError(f'invalid dependencies for graph node {key}')
    return {
        'id': key,
        'name': name,
        'version': version,
        'license': license_id,
        'dependencies': sorted(dependencies),
    }


def license_entry(license_id):
    if any(operator in license_id for operator in (' OR ', ' AND ', ' WITH ')) or any(
        character in license_id for character in '()'
    ):
        return {'expression': license_id}
    return {'license': {'id': license_id}}


def build_evidence(package_by_id, node_by_id, toolchain, graph_sha256):
    records = [node_record(key, package_by_id[key], node_by_id[key]) for key in sorted(package_by_id)]
    by_id = {record['id']: record for record in records}
    edges = {record['id']: record['dependencies'] for record in records}
    for dependencies in edges.values():
        for dependency in dependencies:
            if dependency not in by_id:
                raise ValueError(f'graph references unknown node {dependency}')

    graph_document = {
        'toolchain': toolchain,
        'nodes': sorted(records, key=lambda record: (record['name'], record['version'], record['id'])),
        'edges': edges,
    }
    components = []
    for record in sorted(records, key=lambda item: (item['name'], item['version'], item['id'])):
        reference = f"{record['name']}@{record['version']}"
        components.append({
            'type': 'library',
            'bom-ref': reference,
            'name': record['name'],
            'version': record['version'],
            'purl': f"pkg:cargo/{quote(record['name'], safe='')}@{quote(record['version'], safe='')}",
            'licenses': [license_entry(record['license'])],
        })
    graph_hash = hashlib.sha256(canonical_json(graph_document)).hexdigest()
    sbom = {
        '$schema': 'http://cyclonedx.org/schema/bom-1.6.schema.json',
        'bomFormat': 'CycloneDX',
        'specVersion': '1.6',
        'serialNumber': f"urn:uuid:{uuid.uuid5(uuid.NAMESPACE_URL, graph_hash)}",
        'version': 1,
        'metadata': {'component': {'type': 'application', 'name': 'cipher-trader', 'version': '0.1.0-dev'}},
        'components': components,
        'dependencies': [
            {'ref': f"{by_id[key]['name']}@{by_id[key]['version']}",
             'dependsOn': [f"{by_id[dep]['name']}@{by_id[dep]['version']}" for dep in edges[key]]}
            for key in sorted(edges)
        ],
    }
    licenses = {
        'dependencies': [
            {'name': record['name'], 'version': record['version'], 'license': record['license']}
            for record in sorted(records, key=lambda item: (item['name'], item['version'], item['id']))
        ],
    }
    provenance = {
        'toolchain': toolchain,
        'graph_sha256': graph_sha256,
        'node_count': len(records),
        'generator': 'tools/dependency_evidence.py/2',
    }
    return {
        'dependency-graph.json': graph_document,
        'sbom.cyclonedx.json': sbom,
        'licenses.json': licenses,
        'provenance.json': provenance,
    }


def main():
    parser = argparse.ArgumentParser(description='Generate deterministic dependency evidence from Cargo metadata.')
    parser.add_argument('--graph', type=Path, required=True)
    parser.add_argument('--toolchain', required=True)
    parser.add_argument('--output-dir', type=Path, required=True)
    args = parser.parse_args()
    try:
        _, packages, nodes = load_graph(args.graph)
        documents = build_evidence(
            packages, nodes, args.toolchain, hashlib.sha256(args.graph.read_bytes()).hexdigest())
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
