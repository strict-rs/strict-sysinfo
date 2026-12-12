### Running tests

Run the workspace unit tests, integration tests and doctests for the native feature profile:

```bash
just test-all
```

Use `CI=true just test-all` on a runner without thermal sensors. The existing sensor test checks enumeration on a sensor-equipped host.
