int a = 10;
extern int b;

int c();

int main() {
  b = c();
  a = 5;
  return b + a;
}
