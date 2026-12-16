// Die 18 Rahmen für Personen im Stammbaum: 3 Stile mal 6 Farben. Die
// Bilder liegen in public/rahmen. `oeffnung` ist das durchsichtige Fenster
// in der Mitte, in Prozent von Breite und Höhe; das Bild der Person liegt
// darunter. Erzeugt aus den Vorlagen von Linus (Seitenverhältnis 3:4).

export interface Rahmen {
  id: string;
  stil: "hoher-adel" | "kleiner-adel" | "gewoehnlich";
  farbe: "gold" | "schwarz" | "braun" | "gruen" | "silber" | "rot";
  name: string;
  oeffnung: { x: number; y: number; b: number; h: number };
}

export const STILE = [{"id":"hoher-adel","name":"Hoher Adel"},{"id":"kleiner-adel","name":"Kleiner Adel"},{"id":"gewoehnlich","name":"Gewöhnlich-Edel"}] as const;
export const FARBEN = [{"id":"gold","name":"Gold"},{"id":"schwarz","name":"Schwarz"},{"id":"braun","name":"Braun"},{"id":"gruen","name":"Grün"},{"id":"silber","name":"Silber"},{"id":"rot","name":"Rot"}] as const;

export const RAHMEN: Rahmen[] = [
  {
    "id": "hoher-adel-gold",
    "stil": "hoher-adel",
    "farbe": "gold",
    "name": "Hoher Adel · Gold",
    "oeffnung": {
      "x": 19.61,
      "y": 23.65,
      "b": 60.77,
      "h": 58.09
    }
  },
  {
    "id": "hoher-adel-schwarz",
    "stil": "hoher-adel",
    "farbe": "schwarz",
    "name": "Hoher Adel · Schwarz",
    "oeffnung": {
      "x": 20.44,
      "y": 24.69,
      "b": 59.12,
      "h": 58.71
    }
  },
  {
    "id": "hoher-adel-braun",
    "stil": "hoher-adel",
    "farbe": "braun",
    "name": "Hoher Adel · Braun",
    "oeffnung": {
      "x": 22.38,
      "y": 24.07,
      "b": 55.25,
      "h": 53.73
    }
  },
  {
    "id": "hoher-adel-gruen",
    "stil": "hoher-adel",
    "farbe": "gruen",
    "name": "Hoher Adel · Grün",
    "oeffnung": {
      "x": 22.1,
      "y": 25.31,
      "b": 55.8,
      "h": 54.98
    }
  },
  {
    "id": "hoher-adel-silber",
    "stil": "hoher-adel",
    "farbe": "silber",
    "name": "Hoher Adel · Silber",
    "oeffnung": {
      "x": 20.99,
      "y": 24.48,
      "b": 58.01,
      "h": 57.47
    }
  },
  {
    "id": "hoher-adel-rot",
    "stil": "hoher-adel",
    "farbe": "rot",
    "name": "Hoher Adel · Rot",
    "oeffnung": {
      "x": 23.2,
      "y": 27.8,
      "b": 53.59,
      "h": 51.66
    }
  },
  {
    "id": "kleiner-adel-gold",
    "stil": "kleiner-adel",
    "farbe": "gold",
    "name": "Kleiner Adel · Gold",
    "oeffnung": {
      "x": 12.43,
      "y": 14.11,
      "b": 75.14,
      "h": 77.39
    }
  },
  {
    "id": "kleiner-adel-schwarz",
    "stil": "kleiner-adel",
    "farbe": "schwarz",
    "name": "Kleiner Adel · Schwarz",
    "oeffnung": {
      "x": 14.92,
      "y": 15.15,
      "b": 70.17,
      "h": 74.48
    }
  },
  {
    "id": "kleiner-adel-braun",
    "stil": "kleiner-adel",
    "farbe": "braun",
    "name": "Kleiner Adel · Braun",
    "oeffnung": {
      "x": 14.92,
      "y": 15.77,
      "b": 70.17,
      "h": 73.65
    }
  },
  {
    "id": "kleiner-adel-gruen",
    "stil": "kleiner-adel",
    "farbe": "gruen",
    "name": "Kleiner Adel · Grün",
    "oeffnung": {
      "x": 14.64,
      "y": 16.6,
      "b": 70.99,
      "h": 72.61
    }
  },
  {
    "id": "kleiner-adel-silber",
    "stil": "kleiner-adel",
    "farbe": "silber",
    "name": "Kleiner Adel · Silber",
    "oeffnung": {
      "x": 12.43,
      "y": 14.32,
      "b": 75.14,
      "h": 75.52
    }
  },
  {
    "id": "kleiner-adel-rot",
    "stil": "kleiner-adel",
    "farbe": "rot",
    "name": "Kleiner Adel · Rot",
    "oeffnung": {
      "x": 15.47,
      "y": 15.15,
      "b": 69.06,
      "h": 72.82
    }
  },
  {
    "id": "gewoehnlich-gold",
    "stil": "gewoehnlich",
    "farbe": "gold",
    "name": "Gewöhnlich-Edel · Gold",
    "oeffnung": {
      "x": 13.26,
      "y": 10.37,
      "b": 73.48,
      "h": 79.46
    }
  },
  {
    "id": "gewoehnlich-schwarz",
    "stil": "gewoehnlich",
    "farbe": "schwarz",
    "name": "Gewöhnlich-Edel · Schwarz",
    "oeffnung": {
      "x": 15.75,
      "y": 13.07,
      "b": 68.51,
      "h": 74.07
    }
  },
  {
    "id": "gewoehnlich-braun",
    "stil": "gewoehnlich",
    "farbe": "braun",
    "name": "Gewöhnlich-Edel · Braun",
    "oeffnung": {
      "x": 13.81,
      "y": 10.58,
      "b": 72.38,
      "h": 78.84
    }
  },
  {
    "id": "gewoehnlich-gruen",
    "stil": "gewoehnlich",
    "farbe": "gruen",
    "name": "Gewöhnlich-Edel · Grün",
    "oeffnung": {
      "x": 14.64,
      "y": 12.45,
      "b": 70.72,
      "h": 75.1
    }
  },
  {
    "id": "gewoehnlich-silber",
    "stil": "gewoehnlich",
    "farbe": "silber",
    "name": "Gewöhnlich-Edel · Silber",
    "oeffnung": {
      "x": 13.54,
      "y": 11.2,
      "b": 72.93,
      "h": 77.8
    }
  },
  {
    "id": "gewoehnlich-rot",
    "stil": "gewoehnlich",
    "farbe": "rot",
    "name": "Gewöhnlich-Edel · Rot",
    "oeffnung": {
      "x": 14.64,
      "y": 12.45,
      "b": 70.72,
      "h": 75.31
    }
  }
];

/** Der Rahmen, wenn nichts anderes gewählt ist. */
export const STANDARDRAHMEN = "gewoehnlich-gold";

export const rahmen = (id: string | null | undefined): Rahmen => RAHMEN.find((r) => r.id === id) ?? RAHMEN.find((r) => r.id === STANDARDRAHMEN)!;
export const rahmenbild = (id: string | null | undefined) => `/rahmen/${rahmen(id).id}.png`;
