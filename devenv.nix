{
  pkgs,
  ...
}:

{
  packages = [
    pkgs.gnumake
    pkgs.llvm
  ];

  languages.c.enable = true;
  languages.rust = {
    enable = true;
    channel = "nightly";
  };
}
