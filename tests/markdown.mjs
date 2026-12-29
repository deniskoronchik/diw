import assert from 'node:assert/strict';
import test from 'node:test';
import { docLink, renderMarkdown, startPage } from '../frontend/src/markdown.ts';

const files = ['FAQ.md', 'guides/First steps.md', 'README.md'];

test('Markdown links, images and headings resolve inside the docs folder', () => {
  assert.equal(startPage(files), 'README.md');
  const { headings, html } = renderMarkdown([
    '# Intro',
    '## **First** steps',
    '## First steps',
    '## Начало',
    '[Contents](#first-steps-1)',
    '[Home](../README.md#overview)',
    '![Diagram](../images/example%201.svg)',
    '[Website](https://example.com)',
    '',
    '| A | B |',
    '|---|---|',
    '| 1 | 2 |',
  ].join('\n'), files[1], files);
  assert.deepEqual(headings.map((item) => item.id), ['intro', 'first-steps', 'first-steps-1', 'начало']);
  assert.ok(html.includes('id="doc-начало"'));
  assert.ok(html.includes('href="' + docLink(files[1], 'first-steps-1') + '"'));
  assert.ok(html.includes('href="#docs/README.md#overview"'));
  assert.ok(html.includes('src="/api/docs/image?path=images%2Fexample%201.svg"'));
  assert.match(html, /href="https:\/\/example.com".*rel="noopener noreferrer"/);
  assert.match(html, /<table>/);
});

test('Raw HTML and unsupported URLs do not become active markup', () => {
  const { html } = renderMarkdown([
    '<script>alert(1)</script>',
    '[bad](javascript:alert(1))',
    '[outside](../../secret.md)',
    '![file](file:///photo.jpg)',
    '![outside](../photo.jpg)',
    '[broken](%FF.md)',
  ].join('\n\n'), 'README.md', files);
  assert.doesNotMatch(html, /<script|href=|src=/);
  assert.match(html, /&lt;script&gt;/);
});
