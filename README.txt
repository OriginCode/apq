>> Instruction

Put `abbs = /path/to/your/abbs/tree` in ~/.config/apq.toml.

`apq --help` for usage.

>>> Tutorial

Let's say you have a package "hello", and you want to track the patchset.

First, you clone the source repository "https://github.com/hello/hello.git" and
cd into it.

    git clone https://github.com/hello/hello.git
    cd hello

Then, you need to create or fork the repository to
https://github.com/AOSC-Tracking/hello, and add a new remote called `aosc` to
track the cloned repository.

    git remote add aosc https://github.com/AOSC-Tracking/hello.git

Let's say you want to package hello version 1.0.0. Upstream has tags for each
version. Use `apq` to prepare the tracking branch based on the upstream tag
`release-1.0.0`.

    apq import --package hello --revision release-1.0.0 --version 1.0.0

Now you should be on the `aosc/v1.0.0` branch. This command will also apply
existing patches if available.

Make whatever change you want, commit them, and push thecurrent branch to the
`aosc` remote.

    apq push

Re-generate patches.

    apq export --package hello --revision release-1.0.0

Instead of creating a new tracking repository, you may also work on an existing
tracking repository. You can rebase current patches to a new upstream revision.

Say you are already on the `aosc/v1.0.0` branch, and you want to rebase it to a
new upstream revision `release-1.0.1`.

    apq rebase --revision release-1.0.1 --version 1.0.1

Now you should be on the `aosc/v1.0.1` branch with the rebased patches.
