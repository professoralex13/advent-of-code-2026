#include "stdio.h"
#include "time.h"
#include <assert.h>
#include <stdint.h>
#include <stdlib.h>

FILE *file_stream;

#define MAX_ROW_LENGTH 5

int comp(const void *elem1, const void *elem2) {
  int f = *((int *)elem1);
  int s = *((int *)elem2);

  if (f > s) {
    return 1;
  }

  if (f < s) {
    return -1;
  }

  return 0;
}

int multiply_n(int *list, int len, int n) {
  if (n == 0) {
    return 0;
  }

  qsort(list, len, sizeof(int), comp);

  // Stores [key, count][len]
  int (*counts)[2] = calloc(n, sizeof(int[2]));

  int last_switch = 0;

  for (int i = 1; i < len + 1; i++) {
    if (i == len || list[i] != list[i - 1]) {
      int section_key = list[i - 1];
      int section_count = i - last_switch;

      int smallest_count = counts[0][1];
      int smallest_index = 0;

      for (int j = 0; j < n; j++) {
        if (counts[j][1] < smallest_count) {
          smallest_count = counts[j][1];
          smallest_index = j;
        }
      }

      if (smallest_count < section_count) {
        counts[smallest_index][0] = section_key;
        counts[smallest_index][1] = section_count;
      }

      last_switch = i;
    }
  }

  int product = 1;

  for (int i = 0; i < n; i++) {
    product = product * counts[i][0];
  }

  return product;
}

int main(int argc, char *argv[]) {
  clock_t begin = clock();

  assert(argc == 3);

  char *file_name = argv[1];

  int n = atoi(argv[2]);

  file_stream = fopen(file_name, "r");

  int *list = calloc(n, sizeof(int));

  char current_row[MAX_ROW_LENGTH];

  int i = 0;

  while (i < n && fgets(current_row, MAX_ROW_LENGTH, file_stream)) {
    list[i] = atoi(current_row);

    i++;
  }

  clock_t end = clock();

  printf("%d\n", multiply_n(list, i, 3));
}
