# Security

diw is a local development tool. Run it in a trusted checkout.
The dashboard listens on IPv4 loopback and checks the request host and browser
origin. Local programs can still call the API and change the selected roadmap.
Keep the port private and stop the process when you finish.
The customization preview can read supported image paths inside the
selected project. Files selected with **Browse** stay in the browser until
you save. Saving updates the configuration and writes copies of selected
images to `.diw/artwork/`. Check their contents and metadata before sharing.

Setting `project.docs` lets the local API list, read and edit Markdown in
that folder and serve supported images. Choose a dedicated documentation
folder. The viewer escapes raw HTML. Opening a page or a preview with
remote images sends requests to their hosts.

## Reporting a vulnerability

Please report suspected vulnerabilities privately. On GitHub, use **Security →
Report a vulnerability** if the repository has private reporting enabled.
Otherwise, ask a maintainer for a private channel in an issue without including
details of the vulnerability.

Include the revision, operating system, affected command or endpoint, impact and
a minimal reproduction with synthetic data. Remove credentials, private paths,
commit subjects and real project plans from attachments.

The development branch is the current target for fixes. There are no maintained
release branches yet.
